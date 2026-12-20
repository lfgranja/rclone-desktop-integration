package io.mmdv.rclone

import android.content.Context
import android.content.pm.ProviderInfo
import android.os.ParcelFileDescriptor
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import java.util.Base64

/**
 * Cloud WRITE path against the real backend provided by the operator in
 * `files/cloud-section.ini` (same format as the read test). Writes through
 * the provider (`openDocument "w"`), verifies the content with
 * `operations/getfile`, then removes the probe file.
 */
@RunWith(AndroidJUnit4::class)
class CloudWriteInstrumentedTest {
    @Test
    fun writeThroughTheProviderLandsOnTheCloudBackend() {
        val context = ApplicationProvider.getApplicationContext<Context>()
        val section = File(context.filesDir, "cloud-section.ini")
        assumeTrue("cloud section not provided", section.exists())
        val props = section.readLines()
            .map(String::trim)
            .filter { it.contains('=') && !it.startsWith('#') && !it.startsWith(';') }
            .associate { it.substringBefore('=').trim() to it.substringAfter('=').trim() }
        val type = props["type"] ?: error("cloud section without type")
        val parameters = JSONObject()
        props.filterKeys { it != "type" }.forEach { (key, value) -> parameters.put(key, value) }

        val rpc = GomobileRpc()
        val name = "cloudwrite"
        val created = rpc.call(
            "config/create",
            JSONObject()
                .put("name", name)
                .put("type", type)
                .put("parameters", parameters)
                .put("opt", JSONObject().put("nonInteractive", true))
                .toString(),
        )
        assertEquals(200, created.status)
        val probe = "mmdv-write-probe-${System.currentTimeMillis()}.txt"
        try {
            val write = GomobileWriteBridge(rpc)
            val provider = RcloneDocumentsProvider().apply {
                attachInfo(context, ProviderInfo().apply {
                    authority = "io.mmdv.rclone.test"
                    exported = true
                    grantUriPermissions = true
                    readPermission = android.Manifest.permission.MANAGE_DOCUMENTS
                    writePermission = android.Manifest.permission.MANAGE_DOCUMENTS
                })
                bridge = GomobileStatusBridge(rpc)
                writeBridge = write
                stagedWrite = StagedWrite(File(context.cacheDir, "saf-writes-cloud"), write)
            }

            val payload = "cloud write probe".toByteArray()
            val fd = provider.openDocument(DocumentIds.encode(name, probe), "w", null)
            ParcelFileDescriptor.AutoCloseOutputStream(fd).use { it.write(payload) }

            var content: ByteArray? = null
            val deadline = System.currentTimeMillis() + 20000
            while (System.currentTimeMillis() < deadline && content == null) {
                val result = rpc.call(
                    "operations/getfile",
                    JSONObject()
                        .put("fs", "$name:")
                        .put("remote", probe)
                        .put("offset", 0)
                        .put("count", 4096)
                        .put("base64", true)
                        .toString(),
                )
                if (result.status == 200) {
                    content = Base64.getDecoder().decode(JSONObject(result.output).getString("result"))
                } else {
                    Thread.sleep(200)
                }
            }
            val directSrc = File(context.cacheDir, "direct-probe.txt").apply { writeText("direct") }
            val direct = rpc.call(
                "operations/copyfile",
                JSONObject()
                    .put("srcFs", directSrc.parentFile!!.absolutePath)
                    .put("srcRemote", directSrc.name)
                    .put("dstFs", "$name:")
                    .put("dstRemote", "direct-$probe")
                    .toString(),
            )
            assertTrue(
                "written content should be readable; direct copyfile status=${direct.status} output=${direct.output.take(400)}",
                content != null,
            )
            assertEquals(String(payload), String(content!!))
        } finally {
            for (leftover in listOf(probe, "direct-$probe")) {
                rpc.call("operations/deletefile", JSONObject().put("fs", "$name:").put("remote", leftover).toString())
            }
            sweepProbes(rpc, name)
            rpc.call("config/delete", JSONObject().put("name", name).toString())
        }
    }

    /** Removes every probe this test (or an earlier crashed run) left on the remote. */
    private fun sweepProbes(rpc: GomobileRpc, name: String) {
        val listed = rpc.call("operations/list", JSONObject().put("fs", "$name:").put("remote", "").toString())
        if (listed.status != 200) return
        val list = JSONObject(listed.output).optJSONArray("list") ?: return
        for (index in 0 until list.length()) {
            val itemName = list.optJSONObject(index)?.optString("Name") ?: continue
            if (itemName.startsWith("mmdv-write-probe-") || itemName.startsWith("direct-mmdv-write-probe-")) {
                rpc.call("operations/deletefile", JSONObject().put("fs", "$name:").put("remote", itemName).toString())
            }
        }
    }
}
