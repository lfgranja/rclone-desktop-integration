package io.mmdv.rclone

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import java.nio.file.Files

class StagedWriteTest {
    private class FakeWriteBridge(var uploadResult: Boolean = true) : WriteBridge {
        val uploads = mutableListOf<String>()
        var throwOnUpload = false

        override fun createDirectory(remote: String, path: String): Boolean = true

        override fun upload(remote: String, path: String, source: File): Boolean {
            if (throwOnUpload) error("engine unavailable")
            if (!uploadResult) return false
            uploads += "$remote|$path|${source.readText()}"
            return true
        }

        override fun move(remote: String, from: String, to: String): Boolean = true

        override fun deleteFile(remote: String, path: String): Boolean = true

        override fun deleteDirectory(remote: String, path: String): Boolean = true
    }

    private fun staging(): File = Files.createTempDirectory("saf-writes").toFile().apply { deleteOnExit() }

    @Test
    fun commitUploadsTheStagedContentAndCleansUp() {
        val bridge = FakeWriteBridge()
        val dir = staging()
        val staged = StagedWrite(dir, bridge)
        val session = staged.begin("gdrive|x.txt", "gdrive", "x.txt")!!
        session.output.write("hello".toByteArray())
        assertTrue(session.commit())
        assertEquals(listOf("gdrive|x.txt|hello"), bridge.uploads)
        assertEquals(0, dir.listFiles()?.size)
        assertNull(staged.statusOf("gdrive|x.txt"))
    }

    @Test
    fun failedUploadLeavesNothingBehindAndReportsFailure() {
        val bridge = FakeWriteBridge(uploadResult = false)
        val dir = staging()
        val staged = StagedWrite(dir, bridge)
        val session = staged.begin("gdrive|x.txt", "gdrive", "x.txt")!!
        session.output.write("hello".toByteArray())
        assertFalse(session.commit())
        assertTrue(bridge.uploads.isEmpty())
        assertEquals(0, dir.listFiles()?.size)
        assertNull(staged.statusOf("gdrive|x.txt"))
    }

    @Test
    fun cancelDiscardsTheStagedContent() {
        val bridge = FakeWriteBridge()
        val dir = staging()
        val staged = StagedWrite(dir, bridge)
        val session = staged.begin("gdrive|x.txt", "gdrive", "x.txt")!!
        session.output.write("hello".toByteArray())
        session.cancel()
        assertTrue(bridge.uploads.isEmpty())
        assertEquals(0, dir.listFiles()?.size)
        assertNull(staged.statusOf("gdrive|x.txt"))
    }

    @Test
    fun oneWritePerDocumentAtATime() {
        val staged = StagedWrite(staging(), FakeWriteBridge())
        val first = staged.begin("gdrive|x.txt", "gdrive", "x.txt")!!
        assertNull(staged.begin("gdrive|x.txt", "gdrive", "x.txt"))
        assertEquals(CanonicalState.PENDING_UPLOAD, staged.statusOf("gdrive|x.txt")?.state)
        first.cancel()
        // After the first closes, the document is free again.
        val second = staged.begin("gdrive|x.txt", "gdrive", "x.txt")
        assertNotNull(second)
        second?.cancel()
    }

    @Test
    fun aThrowingBridgeStillReleasesTheDocument() {
        val bridge = FakeWriteBridge().apply { throwOnUpload = true }
        val staged = StagedWrite(staging(), bridge)
        val session = staged.begin("gdrive|x.txt", "gdrive", "x.txt")!!
        assertFalse(session.commit())
        assertNull(staged.statusOf("gdrive|x.txt"))
    }

    @Test
    fun commitAndCancelAreSingleShot() {
        val staged = StagedWrite(staging(), FakeWriteBridge())
        val session = staged.begin("gdrive|x.txt", "gdrive", "x.txt")!!
        assertTrue(session.commit())
        assertFalse(session.commit())
        session.cancel()
    }
}
