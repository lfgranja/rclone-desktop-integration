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

@RunWith(AndroidJUnit4::class)
class RcloneDocumentsProviderInstrumentedTest {
    private class FakeBridge(
        private val status: SafStatus?,
        private val content: ByteArray,
    ) : StatusBridge {
        override fun remotes(): List<String> = listOf("gdrive")
        override fun status(remote: String, path: String): SafStatus? = status
        override fun isDirectory(remote: String, path: String): Boolean = path.isEmpty()
        override fun children(remote: String, path: String): List<RemoteChild> = emptyList()
        override fun size(remote: String, path: String): Long = content.size.toLong()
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
    fun openWithoutLocalBytesFailsClosed() {
        val provider = provider(FakeBridge(SafStatus(CanonicalState.REMOTE_ONLY, null), ByteArray(0)))
        assertThrows(FileNotFoundException::class.java) {
            provider.openDocument(DocumentIds.encode("gdrive", "x"), "r", null)
        }
    }
}
