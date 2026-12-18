package io.mmdv.rclone

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.assertNull
import org.junit.Test

class DocumentIdsTest {
    @Test
    fun roundTripsNamesWithSpacesAndUnicode() {
        for ((remote, path) in listOf(
            "gdrive" to "Music/a b.mp3",
            "onedrive" to "Fotos/ção/日本.png",
            "remote_1" to "",
        )) {
            val id = DocumentIds.encode(remote, path)
            assertEquals(remote to path, DocumentIds.decode(id))
        }
    }

    @Test
    fun rejectsAbsoluteAndTraversalPaths() {
        assertThrows { DocumentIds.encode("gdrive", "/etc/passwd") }
        assertThrows { DocumentIds.encode("gdrive", "a/../../b") }
        assertThrows { DocumentIds.encode("gdrive", "a//b") }
        assertThrows { DocumentIds.encode("gdrive", "a\u0000b") }
        assertNull(DocumentIds.decode("gdrive|" + "%2Fetc%2Fpasswd"))
        assertNull(DocumentIds.decode("gdrive|a%2F..%2F..%2Fb"))
        assertNull(DocumentIds.decode("gdrive|a%2F.%2Fb"))
        assertNull(DocumentIds.decode("gdrive|a%00b"))
    }

    @Test
    fun rejectsUnsafeRemoteNames() {
        for (remote in listOf("a/b", "a|b", "", ".", "..", "a b")) {
            assertThrows { DocumentIds.encode(remote, "x") }
            assertNull(DocumentIds.decode("$remote|x"))
        }
    }

    @Test
    fun rejectsMalformedAndNonCanonicalIds() {
        assertNull(DocumentIds.decode(""))
        assertNull(DocumentIds.decode("gdrive"))
        assertNull(DocumentIds.decode("|path"))
        assertNull(DocumentIds.decode("gdrive|%zz"))
        // %20 and + decode to the same space: only the canonical + is accepted.
        assertNull(DocumentIds.decode("gdrive|a%20b"))
        assertEquals("gdrive" to "a b", DocumentIds.decode("gdrive|a+b"))
        // Invalid UTF-8 percent bytes are rejected, not replaced with U+FFFD.
        assertNull(DocumentIds.decode("gdrive|%FF"))
        // A raw separator inside the path is not canonical (it encodes as %7C).
        assertNull(DocumentIds.decode("gdrive|a|b"))
    }

    @Test
    fun remoteCharsetIsTheConservativeSubset() {
        assertTrue(DocumentIds.isValidRemote("gdrive"))
        for (bad in listOf("", ".", "..", "a b", "a/b", "a|b")) {
            assertFalse(DocumentIds.isValidRemote(bad))
        }
    }

    private fun assertThrows(block: () -> Unit) {
        try {
            block()
        } catch (_: IllegalArgumentException) {
            return
        }
        throw AssertionError("expected IllegalArgumentException")
    }
}
