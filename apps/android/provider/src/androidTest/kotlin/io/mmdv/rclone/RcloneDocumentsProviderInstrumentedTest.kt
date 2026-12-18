package io.mmdv.rclone

import android.content.Context
import android.content.pm.ProviderInfo
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test
import org.junit.runner.RunWith
import java.io.FileInputStream
import java.io.FileNotFoundException
import java.util.Base64

@RunWith(AndroidJUnit4::class)
class RcloneDocumentsProviderInstrumentedTest {
    private class FakeBridge(
        private val status: SafStatus?,
        private val content: ByteArray,
        private val reportedSize: Long? = content.size.toLong(),
    ) : StatusBridge {
        override fun remotes(): List<String> = listOf("gdrive")
        override fun status(remote: String, path: String): SafStatus? = status
        override fun isDirectory(remote: String, path: String): Boolean = path.isEmpty()
        override fun children(remote: String, path: String): List<RemoteChild> = emptyList()
        override fun size(remote: String, path: String): Long? = reportedSize
        override fun read(remote: String, path: String, offset: Long, size: Int): ByteArray {
            if (offset >= content.size) return ByteArray(0)
            val end = minOf(content.size.toLong(), offset + size).toInt()
            return content.copyOfRange(offset.toInt(), end)
        }
    }

    private fun provider(bridge: StatusBridge): RcloneDocumentsProvider {
        val context = ApplicationProvider.getApplicationContext<Context>()
        val provider = RcloneDocumentsProvider()
        provider.attachInfo(context, ProviderInfo().apply {
            authority = "io.mmdv.rclone.test"
            exported = true
            grantUriPermissions = true
            readPermission = android.Manifest.permission.MANAGE_DOCUMENTS
            writePermission = android.Manifest.permission.MANAGE_DOCUMENTS
        })
        provider.bridge = bridge
        return provider
    }

    @Test
    fun proxyFileDescriptorServesLocalBytes() {
        val bytes = "hello from the local copy".encodeToByteArray()
        val provider = provider(FakeBridge(SafStatus(CanonicalState.LOCAL_AVAILABLE, null), bytes))
        val descriptor = provider.openDocument(DocumentIds.encode("gdrive", "x"), "r", null)
        val read = FileInputStream(descriptor.fileDescriptor).use { it.readBytes() }
        assertEquals(bytes.decodeToString(), read.decodeToString())
        descriptor.close()
    }

    @Test
    fun openWithoutSizeFailsClosed() {
        val provider = provider(
            FakeBridge(SafStatus(CanonicalState.REMOTE_ONLY, null), ByteArray(0), reportedSize = null),
        )
        assertThrows(FileNotFoundException::class.java) {
            provider.openDocument(DocumentIds.encode("gdrive", "x"), "r", null)
        }
    }

    @Test
    fun openDocumentServesBytesThroughTheGoEngine() {
        val context = ApplicationProvider.getApplicationContext<Context>()
        val payload = "librclone byte path".encodeToByteArray()
        val source = java.io.File(context.cacheDir, "bridge-probe.txt").apply { writeBytes(payload) }

        val rpc = GomobileRpc()
        val created = rpc.call(
            "config/create",
            """{"name":"bridgeprobe","type":"memory","parameters":{}}""",
        )
        assertEquals(200, created.status)
        try {
            // Named memory remote seeded from the local file in the same
            // engine process; bucket-prefixed so `operations/list` reports
            // a real Size for the object. `_async:false` makes the fixture
            // settle synchronous instead of relying on any read warm-up.
            val copied = rpc.call(
                "operations/copyfile",
                org.json.JSONObject()
                    .put("srcFs", "/")
                    .put("srcRemote", source.absolutePath)
                    .put("dstFs", "bridgeprobe:")
                    .put("dstRemote", "bucket/bridge-probe.txt")
                    .put("_async", false)
                    .toString(),
            )
            assertEquals("copyfile: ${copied.output}", 200, copied.status)

            // Deterministic fixture settle: poll the listing (the same call
            // openDocument's size gate makes first) until the object reports
            // its full size. No getfile/bridge read happens before opening.
            var settled = false
            var lastList = ""
            repeat(50) {
                val listed = rpc.call("operations/list", """{"fs":"bridgeprobe:","remote":"bucket"}""")
                lastList = listed.output
                val list = try {
                    org.json.JSONObject(listed.output).optJSONArray("list")
                } catch (_: org.json.JSONException) {
                    null
                }
                if (list != null) {
                    for (i in 0 until list.length()) {
                        val item = list.optJSONObject(i)
                        if (item != null && item.optString("Name") == "bridge-probe.txt" && item.optLong("Size") == payload.size.toLong()) {
                            settled = true
                            break
                        }
                    }
                }
                if (!settled) Thread.sleep(100)
            }
            assertEquals("fixture settle list=$lastList", true, settled)

            // The engine's config cache may not immediately see a section
            // created moments ago: a first `operations/getfile` on the
            // joined fs string can fail with "didn't find section in config
            // file" (observed on device, diagD fixture) even though listing
            // works via the already-cached Fs. Poll getfile itself until the
            // fixture object is readable, then exercise the provider.
            val expectedB64 = Base64.getEncoder().encodeToString(payload)
            var readable = false
            var lastGet = ""
            for (attempt in 0 until 100) {
                val got = rpc.call(
                    "operations/getfile",
                    """{"fs":"bridgeprobe:","remote":"bucket/bridge-probe.txt","offset":0,"count":19,"base64":true}""",
                )
                lastGet = "${got.status}:${got.output}"
                if (got.status == 200 && got.output.contains(expectedB64)) {
                    readable = true
                    break
                }
                Thread.sleep(100)
            }
            assertEquals("fixture settle getfile=$lastGet", true, readable)

            val provider = provider(GomobileStatusBridge(rpc))
            val descriptor = provider.openDocument(
                DocumentIds.encode("bridgeprobe", "bucket/bridge-probe.txt"),
                "r",
                null,
            )
            try {
                val read = FileInputStream(descriptor.fileDescriptor).use { it.readBytes() }
                assertEquals(payload.decodeToString(), read.decodeToString())
            } finally {
                descriptor.close()
            }
        } finally {
            rpc.call("config/delete", """{"name":"bridgeprobe"}""")
            source.delete()
        }
    }

}
