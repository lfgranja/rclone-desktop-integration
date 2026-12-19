package io.mmdv.rclone

import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract.Document
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.io.File
import java.io.FileNotFoundException
import java.nio.file.Files

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class RcloneDocumentsWriteTest {
    private class FakeBridge(private val dirs: Set<String> = emptySet()) : StatusBridge {
        override fun remotes(): List<String> = listOf("gdrive")
        override fun status(remote: String, path: String): SafStatus? = null
        override fun isDirectory(remote: String, path: String): Boolean =
            path.isEmpty() || dirs.contains("$remote|$path")
        override fun children(remote: String, path: String): List<RemoteChild> = emptyList()
        override fun size(remote: String, path: String): Long? = null
        override fun read(remote: String, path: String, offset: Long, size: Int): ByteArray? = null
    }

    private class FakeWriteBridge : WriteBridge {
        val calls = mutableListOf<String>()
        val uploads: MutableList<String> = java.util.concurrent.CopyOnWriteArrayList()

        override fun createDirectory(remote: String, path: String): Boolean {
            calls += "mkdir|$remote|$path"
            return true
        }

        override fun upload(remote: String, path: String, source: File): Boolean {
            uploads += "$remote|$path|${source.readText()}"
            return true
        }

        override fun move(remote: String, from: String, to: String): Boolean {
            calls += "move|$remote|$from|$to"
            return true
        }

        override fun deleteFile(remote: String, path: String): Boolean {
            calls += "deleteFile|$remote|$path"
            return true
        }

        override fun deleteDirectory(remote: String, path: String): Boolean {
            calls += "rmdir|$remote|$path"
            return true
        }
    }

    private val staging: File = Files.createTempDirectory("saf-write-test").toFile().apply { deleteOnExit() }

    private fun provider(
        bridge: StatusBridge = FakeBridge(),
        write: WriteBridge = FakeWriteBridge(),
    ): RcloneDocumentsProvider =
        Robolectric.setupContentProvider(RcloneDocumentsProvider::class.java).also {
            it.bridge = bridge
            it.writeBridge = write
            it.stagedWrite = StagedWrite(staging, write)
        }

    private fun waitFor(timeoutMs: Long = 5000, condition: () -> Boolean): Boolean {
        val deadline = System.currentTimeMillis() + timeoutMs
        while (System.currentTimeMillis() < deadline) {
            if (condition()) return true
            Thread.sleep(20)
        }
        return condition()
    }

    @Test
    fun createsDirectoriesAndFiles() {
        val write = FakeWriteBridge()
        val provider = provider(write = write)
        val dirId = provider.createDocument(DocumentIds.encode("gdrive", ""), Document.MIME_TYPE_DIR, "nova")
        assertEquals(DocumentIds.encode("gdrive", "nova"), dirId)
        val fileId = provider.createDocument(dirId, "text/plain", "a.txt")
        assertEquals(DocumentIds.encode("gdrive", "nova/a.txt"), fileId)
        assertEquals(listOf("mkdir|gdrive|nova"), write.calls)
        assertEquals(listOf("gdrive|nova/a.txt|"), write.uploads)
    }

    @Test
    fun rejectsUnsafeDisplayNames() {
        val provider = provider()
        for (name in listOf("", ".", "..", "a/b", "a\u0000b")) {
            assertThrows(IllegalArgumentException::class.java) {
                provider.createDocument(DocumentIds.encode("gdrive", ""), "text/plain", name)
            }
        }
    }

    @Test
    fun deletesFilesDirectoriesButNeverTheRoot() {
        val write = FakeWriteBridge()
        val provider = provider(FakeBridge(dirs = setOf("gdrive|d")), write)
        provider.deleteDocument(DocumentIds.encode("gdrive", "a.txt"))
        provider.deleteDocument(DocumentIds.encode("gdrive", "d"))
        assertEquals(listOf("deleteFile|gdrive|a.txt", "rmdir|gdrive|d"), write.calls)
        assertThrows(FileNotFoundException::class.java) {
            provider.deleteDocument(DocumentIds.encode("gdrive", ""))
        }
    }

    @Test
    fun renamesWithinTheSameRemote() {
        val write = FakeWriteBridge()
        val provider = provider(write = write)
        val newId = provider.renameDocument(DocumentIds.encode("gdrive", "dir/a.txt"), "b.txt")
        assertEquals(DocumentIds.encode("gdrive", "dir/b.txt"), newId)
        assertEquals(listOf("move|gdrive|dir/a.txt|dir/b.txt"), write.calls)
    }

    @Test
    fun isChildDocumentFollowsTheHierarchy() {
        val provider = provider()
        val root = DocumentIds.encode("gdrive", "")
        val dir = DocumentIds.encode("gdrive", "dir")
        val child = DocumentIds.encode("gdrive", "dir/a.txt")
        assertTrue(provider.isChildDocument(root, child))
        assertTrue(provider.isChildDocument(dir, child))
        assertFalse(provider.isChildDocument(dir, dir))
        assertFalse(provider.isChildDocument(child, dir))
        assertFalse(provider.isChildDocument(dir, DocumentIds.encode("other", "dir/a.txt")))
        assertFalse(provider.isChildDocument("garbage", child))
    }

    @Test
    fun openDocumentForWriteStreamsToTheEngineOnClose() {
        val write = FakeWriteBridge()
        val provider = provider(write = write)
        val fd = provider.openDocument(DocumentIds.encode("gdrive", "x.txt"), "w", null)
        ParcelFileDescriptor.AutoCloseOutputStream(fd).use { it.write("hello".toByteArray()) }
        assertTrue(waitFor { write.uploads.isNotEmpty() })
        assertEquals("gdrive|x.txt|hello", write.uploads.single())
    }

    @Test
    fun closingWithoutBytesNeverTouchesTheDestination() {
        val write = FakeWriteBridge()
        val provider = provider(write = write)
        val id = DocumentIds.encode("gdrive", "x.txt")
        provider.openDocument(id, "w", null).close()
        assertTrue(waitFor { provider.stagedWrite?.statusOf(id) == null })
        assertTrue(write.uploads.isEmpty())
    }

    @Test
    fun directoryRenameIsRefusedAndADeleteDuringAWriteIsBusy() {
        val write = FakeWriteBridge()
        val provider = provider(FakeBridge(dirs = setOf("gdrive|d")), write)
        assertThrows(FileNotFoundException::class.java) {
            provider.renameDocument(DocumentIds.encode("gdrive", "d"), "e")
        }
        val id = DocumentIds.encode("gdrive", "x.txt")
        val session = provider.stagedWrite!!.begin(id, "gdrive", "x.txt")!!
        assertThrows(FileNotFoundException::class.java) { provider.deleteDocument(id) }
        session.cancel()
    }

    @Test
    fun isChildDocumentDoesNotMatchSiblingPrefixes() {
        val provider = provider()
        assertFalse(
            provider.isChildDocument(
                DocumentIds.encode("gdrive", "dir"),
                DocumentIds.encode("gdrive", "dir2/a.txt"),
            ),
        )
    }

    @Test
    fun openDocumentForWriteRefusesDirectoriesAndUnsupportedModes() {
        val provider = provider(FakeBridge(dirs = setOf("gdrive|d")))
        assertThrows(FileNotFoundException::class.java) {
            provider.openDocument(DocumentIds.encode("gdrive", "d"), "w", null)
        }
        assertThrows(FileNotFoundException::class.java) {
            provider.openDocument(DocumentIds.encode("gdrive", "x.txt"), "wa", null)
        }
    }
}
