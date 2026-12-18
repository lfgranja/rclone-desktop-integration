package io.mmdv.rclone

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class GomobileStatusBridgeTest {
    private class FakeRpc(
        private val listJson: String,
        private val status: Int = 200,
    ) : RcloneRpc {
        override fun call(method: String, params: String): RpcResult =
            if (method == "operations/list") RpcResult(listJson, status) else RpcResult("{}", 500)
    }

    private fun bridge(listJson: String, status: Int = 200) =
        GomobileStatusBridge(FakeRpc(listJson, status))

    private val oneFile = """{"list":[{"Name":"file.txt","Path":"dir/file.txt","Size":19,"IsDir":false}]}"""

    @Test
    fun sizeReturnsReportedFileSize() {
        assertEquals(19L, bridge(oneFile).size("gdrive", "dir/file.txt"))
    }

    @Test
    fun sizeRejectsDirectoriesEvenWithPositiveSize() {
        val listing = """{"list":[{"Name":"dir","Path":"dir","Size":70,"IsDir":true}]}"""
        assertNull(bridge(listing).size("gdrive", "dir"))
    }

    @Test
    fun sizeRejectsNegativeAndMissingSizes() {
        val negative = """{"list":[{"Name":"bucket","Path":"bucket","Size":-1,"IsDir":false}]}"""
        assertNull(bridge(negative).size("gdrive", "bucket"))
        val missing = """{"list":[{"Name":"file.txt","Path":"file.txt","IsDir":false}]}"""
        assertNull(bridge(missing).size("gdrive", "file.txt"))
    }

    @Test
    fun sizeReturnsNullWhenEntryAbsentOrListingFails() {
        assertNull(bridge("""{"list":[]}""").size("gdrive", "dir/file.txt"))
        assertNull(bridge(oneFile, status = 500).size("gdrive", "dir/file.txt"))
    }

    @Test
    fun isDirectoryReadsParentListing() {
        assertEquals(true, bridge("""{"list":[{"Name":"dir","IsDir":true}]}""").isDirectory("gdrive", "dir"))
        assertEquals(false, bridge(oneFile).isDirectory("gdrive", "dir/file.txt"))
        assertNull(bridge("""{"list":[]}""").isDirectory("gdrive", "dir/file.txt"))
    }

    @Test
    fun isDirectoryTreatsRootAsDirectoryWithoutRpc() {
        assertEquals(true, bridge("not json", status = 500).isDirectory("gdrive", ""))
    }
}
