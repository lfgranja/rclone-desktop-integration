package io.mmdv.rclone

import org.junit.Assert.assertEquals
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
    }

    @Test
    fun rejectsUnsafeRemoteNames() {
        assertThrows { DocumentIds.encode("a/b", "x") }
        assertThrows { DocumentIds.encode("a|b", "x") }
        assertThrows { DocumentIds.encode("", "x") }
    }

    @Test
    fun rejectsMalformedIds() {
        assertNull(DocumentIds.decode(""))
        assertNull(DocumentIds.decode("gdrive"))
        assertNull(DocumentIds.decode("|path"))
        assertNull(DocumentIds.decode("gdrive|%zz"))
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
