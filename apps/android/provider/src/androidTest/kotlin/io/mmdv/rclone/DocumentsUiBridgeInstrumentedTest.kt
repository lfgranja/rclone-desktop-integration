package io.mmdv.rclone

import android.content.ContentResolver
import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File

/**
 * End-to-end probe of the SAF provider through the real system resolver,
 * the same IPC surface DocumentsUI uses.
 *
 * Seeds a named memory remote in the engine of this process, then waits (up
 * to [WAIT_MS]) for an external marker file so an operator or script can
 * drive DocumentsUI against the seeded root before the assertions run.
 */
@RunWith(AndroidJUnit4::class)
class DocumentsUiBridgeInstrumentedTest {
    private val marker: File
        get() {
            val dir = ApplicationProvider.getApplicationContext<Context>()
                .getExternalFilesDir(null) ?: error("no external files dir")
            return File(dir, MARKER_NAME)
        }

    @Test
    fun providerServesSeededRemoteThroughTheResolver() {
        val context = ApplicationProvider.getApplicationContext<Context>()
        val payload = "documentsui probe payload".encodeToByteArray()
        val source = File(context.cacheDir, "ui-probe.txt").apply { writeBytes(payload) }
        marker.delete()

        val rpc = GomobileRpc()
        val created = rpc.call(
            "config/create",
            """{"name":"uiprobe","type":"memory","parameters":{}}""",
        )
        assertEquals("create: ${created.output}", 200, created.status)
        try {
            val copied = rpc.call(
                "operations/copyfile",
                org.json.JSONObject()
                    .put("srcFs", "/")
                    .put("srcRemote", source.absolutePath)
                    .put("dstFs", "uiprobe:")
                    .put("dstRemote", "bucket/ui-probe.txt")
                    .put("_async", false)
                    .toString(),
            )
            assertEquals("copyfile: ${copied.output}", 200, copied.status)

            // Fixture settle through the same call openDocument's size gate
            // makes first (see the 230 evidence for the config-cache caveat).
            val bridge = GomobileStatusBridge(rpc)
            var size: Long? = null
            for (attempt in 0 until 100) {
                size = bridge.size("uiprobe", "bucket/ui-probe.txt")
                if (size == payload.size.toLong()) break
                Thread.sleep(100)
            }
            assertEquals(payload.size.toLong(), size)

            // Let an external driver browse DocumentsUI while this process
            // keeps the seeded remote alive.
            val deadline = System.currentTimeMillis() + WAIT_MS
            while (!marker.exists() && System.currentTimeMillis() < deadline) {
                Thread.sleep(250)
            }

            val resolver: ContentResolver = context.contentResolver
            val authority = "io.mmdv.rclone.documents"
            val roots = resolver.query(
                Uri.parse("content://$authority/root"),
                arrayOf(
                    DocumentsContract.Root.COLUMN_ROOT_ID,
                    DocumentsContract.Root.COLUMN_TITLE,
                ),
                null,
                null,
                null,
            )?.use { cursor ->
                buildList {
                    while (cursor.moveToNext()) add(cursor.getString(0) to cursor.getString(1))
                }
            } ?: emptyList()
            assertTrue("roots=$roots", roots.any { it.first == "uiprobe" })

            val fileId = DocumentIds.encode("uiprobe", "bucket/ui-probe.txt")
            val uri = DocumentsContract.buildDocumentUri(authority, fileId)
            val bytes = resolver.openInputStream(uri)?.use { it.readBytes() }
            org.junit.Assert.assertArrayEquals(payload, bytes)

            val document = resolver.query(
                uri,
                arrayOf(
                    DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                    DocumentsContract.Document.COLUMN_MIME_TYPE,
                ),
                null,
                null,
                null,
            )?.use { cursor ->
                cursor.moveToFirst()
                cursor.getString(0) to cursor.getString(1)
            }
            assertEquals("ui-probe.txt" to "application/octet-stream", document)
        } finally {
            rpc.call("config/delete", """{"name":"uiprobe"}""")
            source.delete()
            marker.delete()
        }
    }

    /**
     * Proves a real cloud file is served by the provider when the operator
     * supplies a cloud config section at `filesDir/cloud-section.ini`
     * (INI `key=value` lines, never printed). The driver pushes it through
     * `run-as` and the test deletes it in `finally`.
     *
     * `opt.nonInteractive` is load-bearing on Android: when the engine wants
     * to refresh/re-authorize interactively it tries to bind the OAuth
     * webserver on 127.0.0.1:53682, which fails on the device ("socket:
     * permission denied"); nonInteractive turns that into returned
     * questions/error instead of a crash path.
     */
    @Test
    fun cloudFileThroughTheProviderWhenCloudSectionIsProvided() {
        val context = ApplicationProvider.getApplicationContext<Context>()
        val section = File(context.filesDir, "cloud-section.ini")
        org.junit.Assume.assumeTrue("cloud section not provided", section.exists())
        val rpc = GomobileRpc()
        try {
            val props = section.readLines()
                .map(String::trim)
                .filter { it.contains('=') && !it.startsWith('#') && !it.startsWith(';') }
                .associate { it.substringBefore('=').trim() to it.substringAfter('=').trim() }
            val type = props["type"] ?: error("cloud section without type")
            val parameters = org.json.JSONObject()
            props.filterKeys { it != "type" }.forEach { (key, value) -> parameters.put(key, value) }

            val created = rpc.call(
                "config/create",
                org.json.JSONObject()
                    .put("name", "cloudprobe")
                    .put("type", type)
                    .put("parameters", parameters)
                    .put("opt", org.json.JSONObject().put("nonInteractive", true))
                    .toString(),
            )
            // Never embed the raw output: it can echo the parameters (token).
            val createError = try {
                org.json.JSONObject(created.output).optString("error")
            } catch (_: org.json.JSONException) {
                "unparseable"
            }
            assertEquals("create failed: $createError", 200, created.status)

            var bestPath: String? = null
            var bestSize = Long.MAX_VALUE
            for (attempt in 0 until 120) {
                val listed = rpc.call("operations/list", """{"fs":"cloudprobe:","remote":""}""")
                val list = try {
                    org.json.JSONObject(listed.output).optJSONArray("list")
                } catch (_: org.json.JSONException) {
                    null
                }
                if (list != null) {
                    for (index in 0 until list.length()) {
                        val item = list.optJSONObject(index) ?: continue
                        if (item.optBoolean("IsDir")) continue
                        val size = item.optLong("Size")
                        if (size <= 0 || size > 1_000_000) continue
                        val candidate = item.optString("Path")
                        val encodable = try {
                            DocumentIds.encode("cloudprobe", candidate)
                            true
                        } catch (_: IllegalArgumentException) {
                            false
                        }
                        if (encodable && size < bestSize) {
                            bestPath = candidate
                            bestSize = size
                        }
                    }
                }
                if (bestPath != null) break
                Thread.sleep(500)
            }
            org.junit.Assume.assumeTrue("no small file in the cloud root listing", bestPath != null)
            val path: String = bestPath ?: return
            val size: Long = bestSize

            val direct = rpc.call(
                "operations/getfile",
                org.json.JSONObject()
                    .put("fs", "cloudprobe:")
                    .put("remote", path)
                    .put("offset", 0)
                    .put("count", size.toInt())
                    .put("base64", true)
                    .toString(),
            )
            val directError = try {
                org.json.JSONObject(direct.output).optString("error")
            } catch (_: org.json.JSONException) {
                "unparseable"
            }
            assertEquals("getfile failed: ${directError.take(160)}", 200, direct.status)
            val expected = java.util.Base64.getDecoder()
                .decode(org.json.JSONObject(direct.output).getString("result"))

            val provider = provider(GomobileStatusBridge(rpc))
            val descriptor = provider.openDocument(DocumentIds.encode("cloudprobe", path), "r", null)
            val served = try {
                java.io.FileInputStream(descriptor.fileDescriptor).use { it.readBytes() }
            } finally {
                descriptor.close()
            }
            org.junit.Assert.assertArrayEquals("path=$path size=$size", expected, served)
        } finally {
            rpc.call("config/delete", """{"name":"cloudprobe"}""")
            section.delete()
        }
    }

    private fun provider(bridge: StatusBridge): RcloneDocumentsProvider {
        val context = ApplicationProvider.getApplicationContext<Context>()
        val provider = RcloneDocumentsProvider()
        provider.attachInfo(context, android.content.pm.ProviderInfo().apply {
            authority = "io.mmdv.rclone.cloudtest"
            exported = true
            grantUriPermissions = true
            readPermission = android.Manifest.permission.MANAGE_DOCUMENTS
            writePermission = android.Manifest.permission.MANAGE_DOCUMENTS
        })
        provider.bridge = bridge
        return provider
    }

    private companion object {
        const val MARKER_NAME = "ui-wait-done"
        const val WAIT_MS = 180_000L
    }
}
