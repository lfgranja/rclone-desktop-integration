package io.mmdv.rclone

import android.content.Context
import android.content.pm.ProviderInfo
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test
import org.junit.runner.RunWith
import java.io.FileInputStream
import java.io.FileNotFoundException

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
            // a real Size for the object.
            val copied = rpc.call(
                "operations/copyfile",
                org.json.JSONObject()
                    .put("srcFs", "/")
                    .put("srcRemote", source.absolutePath)
                    .put("dstFs", "bridgeprobe:")
                    .put("dstRemote", "bucket/bridge-probe.txt")
                    .toString(),
            )
            assertEquals("copyfile: ${copied.output}", 200, copied.status)

            val listed = rpc.call(
                "operations/list",
                """{"fs":"bridgeprobe:","remote":"bucket"}""",
            )
            val rawGet = rpc.call(
                "operations/getfile",
                """{"fs":"bridgeprobe:","remote":"bucket/bridge-probe.txt","offset":0,"count":19,"base64":true}""",
            )
            assertEquals("list: ${listed.output}", 200, listed.status)
            assertEquals("getfile: ${rawGet.output}", 200, rawGet.status)

            val engineBridge = GomobileStatusBridge(rpc)
            assertEquals("list=${listed.output}", payload.size.toLong(), engineBridge.size("bridgeprobe", "bucket/bridge-probe.txt"))
            assertArrayEquals("getfile=${rawGet.output}", payload, engineBridge.read("bridgeprobe", "bucket/bridge-probe.txt", 0, payload.size))

            val provider = provider(engineBridge)
            val descriptor = provider.openDocument(
                DocumentIds.encode("bridgeprobe", "bucket/bridge-probe.txt"),
                "r",
                null,
            )
            val read = FileInputStream(descriptor.fileDescriptor).use { it.readBytes() }
            descriptor.close()
            assertEquals(payload.decodeToString(), read.decodeToString())
        } finally {
            rpc.call("config/delete", """{"name":"bridgeprobe"}""")
        }
    }
}
