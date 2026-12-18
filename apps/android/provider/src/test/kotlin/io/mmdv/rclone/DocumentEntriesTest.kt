package io.mmdv.rclone

import android.provider.DocumentsContract.Document
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class DocumentEntriesTest {
    @Test
    fun rootUsesTheRemoteAndAnEmptyPath() {
        val root = DocumentEntries.root("gdrive")
        assertEquals("gdrive", root.displayName)
        assertEquals(Document.MIME_TYPE_DIR, root.mimeType)
        assertEquals("gdrive" to "", DocumentIds.decode(root.documentId))
        assertNull(root.summary)
        assertNull(root.stateKey)
        assertNull(root.percentage)
    }

    @Test
    fun fileCarriesStatusAndUploadPercentage() {
        val entry = DocumentEntries.document(
            remote = "gdrive",
            path = "Music/a.mp3",
            isDirectory = false,
            status = SafStatus(CanonicalState.UPLOADING, 75),
        )
        assertEquals("a.mp3", entry.displayName)
        assertEquals("application/octet-stream", entry.mimeType)
        assertEquals("uploading", entry.stateKey)
        assertEquals(75, entry.percentage)
        assertEquals("uploading 75%", entry.summary)
        assertEquals("gdrive" to "Music/a.mp3", DocumentIds.decode(entry.documentId))
    }

    @Test
    fun directoryCarriesTheDirectoryMime() {
        val entry = DocumentEntries.document("gdrive", "Music", isDirectory = true, status = null)
        assertEquals(Document.MIME_TYPE_DIR, entry.mimeType)
        assertNull(entry.summary)
    }

    @Test
    fun partialStateCarriesThePartialFlag() {
        val entry = DocumentEntries.document("gdrive", "x", isDirectory = false, status = SafStatus(CanonicalState.PARTIAL, null))
        assertTrue(entry.partial)
    }

    @Test
    fun nonPartialStatesDoNotCarryTheFlag() {
        assertFalse(DocumentEntries.document("gdrive", "x", isDirectory = false, status = SafStatus(CanonicalState.UPLOADING, 50)).partial)
        assertFalse(DocumentEntries.document("gdrive", "x", isDirectory = false, status = null).partial)
    }

    @Test
    fun directoriesNeverCarryThePartialFlag() {
        assertFalse(DocumentEntries.document("gdrive", "dir", isDirectory = true, status = SafStatus(CanonicalState.PARTIAL, null)).partial)
    }

    @Test
    fun usableRemotesSkipsNamesOutsideTheCharset() {
        assertEquals(
            listOf("gdrive", "onedrive"),
            DocumentEntries.usableRemotes(listOf("gdrive", "a b", ".", "..", "onedrive", "a/b")),
        )
    }

    @Test
    fun statusWithoutPercentageSummarizesTheState() {
        val entry = DocumentEntries.document(
            "gdrive",
            "x",
            isDirectory = false,
            status = SafStatus(CanonicalState.REMOTE_ONLY, null),
        )
        assertEquals("remote_only", entry.summary)
        assertNull(entry.percentage)
    }
}
