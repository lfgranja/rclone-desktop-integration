package io.mmdv.rclone

import android.provider.DocumentsContract.Document
import android.provider.DocumentsContract.Root
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.io.FileNotFoundException

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class RcloneDocumentsProviderTest {
    private class FakeBridge(
        private val remotes: List<String> = listOf("gdrive", "a b", "onedrive"),
        private val statuses: Map<String, SafStatus> = emptyMap(),
        private val children: Map<String, List<RemoteChild>> = emptyMap(),
        private val sizes: Map<String, Long> = emptyMap(),
    ) : StatusBridge {
        override fun remotes(): List<String> = remotes
        override fun status(remote: String, path: String): SafStatus? = statuses["$remote|$path"]
        override fun isDirectory(remote: String, path: String): Boolean = path.isEmpty()
        override fun children(remote: String, path: String): List<RemoteChild> =
            children["$remote|$path"] ?: emptyList()
        override fun size(remote: String, path: String): Long? = sizes["$remote|$path"]
        override fun read(remote: String, path: String, offset: Long, size: Int): ByteArray? = null
    }

    private fun provider(bridge: StatusBridge): RcloneDocumentsProvider =
        Robolectric.setupContentProvider(RcloneDocumentsProvider::class.java).also { it.bridge = bridge }

    @Test
    fun rootsExposeOnlyUsableRemotes() {
        val cursor = provider(FakeBridge()).queryRoots(null)
        assertEquals(2L, cursor.count.toLong())
        cursor.moveToFirst()
        assertEquals("gdrive", cursor.getString(cursor.getColumnIndex(Root.COLUMN_ROOT_ID)))
        assertEquals("gdrive", cursor.getString(cursor.getColumnIndex(Root.COLUMN_TITLE)))
        cursor.moveToNext()
        assertEquals("onedrive", cursor.getString(cursor.getColumnIndex(Root.COLUMN_ROOT_ID)))
    }

    @Test
    fun documentCarriesStateAndPercentage() {
        val bridge = FakeBridge(
            statuses = mapOf("gdrive|x" to SafStatus(CanonicalState.UPLOADING, 75)),
        )
        val cursor = provider(bridge).queryDocument(DocumentIds.encode("gdrive", "x"), null)
        assertTrue(cursor.moveToFirst())
        assertEquals("uploading", cursor.getString(cursor.getColumnIndex("mdmv_state")))
        assertEquals(75L, cursor.getInt(cursor.getColumnIndex("mdmv_percentage")).toLong())
        assertEquals("uploading 75%", cursor.getString(cursor.getColumnIndex(Document.COLUMN_SUMMARY)))
    }

    @Test
    fun childrenComeFromTheBridge() {
        val bridge = FakeBridge(
            children = mapOf(
                "gdrive|" to listOf(RemoteChild("dir/a.txt", false), RemoteChild("dir", true)),
            ),
        )
        val cursor = provider(bridge).queryChildDocuments(DocumentIds.encode("gdrive", ""), null, null as String?)
        assertEquals(2L, cursor.count.toLong())
        cursor.moveToFirst()
        assertEquals("a.txt", cursor.getString(cursor.getColumnIndex(Document.COLUMN_DISPLAY_NAME)))
        cursor.moveToNext()
        assertEquals(Document.MIME_TYPE_DIR, cursor.getString(cursor.getColumnIndex(Document.COLUMN_MIME_TYPE)))
    }

    @Test
    fun unknownDocumentFailsClosed() {
        val provider = provider(FakeBridge())
        assertThrows(FileNotFoundException::class.java) { provider.queryDocument("not-an-id", null) }
    }

    @Test
    fun openFailsClosedWhenSizeUnavailable() {
        // Bytes no longer gate on VFS status (open-document decision, line
        // 68); the fail-closed gate is an unanswerable size. The default
        // FakeBridge reports no size for any path.
        val provider = provider(FakeBridge())
        assertThrows(FileNotFoundException::class.java) {
            provider.openDocument(DocumentIds.encode("gdrive", "x"), "r", null)
        }
    }

    @Test
    fun openRejectsDirectories() {
        val provider = provider(FakeBridge())
        assertThrows(FileNotFoundException::class.java) {
            provider.openDocument(DocumentIds.encode("gdrive", ""), "r", null)
        }
    }
}
