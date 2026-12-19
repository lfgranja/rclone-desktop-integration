package io.mmdv.rclone

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class GomobileWriteBridgeTest {
    private class FakeRpc(private val status: Int = 200, private val boom: Boolean = false) : RcloneRpc {
        val calls = mutableListOf<Pair<String, JSONObject>>()

        override fun call(method: String, params: String): RpcResult {
            calls += method to JSONObject(params)
            if (boom) error("engine unavailable")
            return RpcResult("{}", status)
        }
    }

    private val staging = File.createTempFile("write-bridge-", ".txt").apply {
        writeText("hello")
        deleteOnExit()
    }

    @Test
    fun uploadCopiesTheStagingFileThroughTheEngine() {
        val rpc = FakeRpc()
        assertTrue(GomobileWriteBridge(rpc).upload("probe", "dir/up.txt", staging))
        val (method, params) = rpc.calls.single()
        assertEquals("operations/copyfile", method)
        assertEquals(staging.parentFile?.absolutePath, params.getString("srcFs"))
        assertEquals(staging.name, params.getString("srcRemote"))
        assertEquals("probe:", params.getString("dstFs"))
        assertEquals("dir/up.txt", params.getString("dstRemote"))
    }

    @Test
    fun metadataUsesTheMatchingOperations() {
        val rpc = FakeRpc()
        val bridge = GomobileWriteBridge(rpc)
        assertTrue(bridge.createDirectory("probe", "d"))
        assertTrue(bridge.move("probe", "a.txt", "b.txt"))
        assertTrue(bridge.deleteFile("probe", "b.txt"))
        assertTrue(bridge.deleteDirectory("probe", "d"))
        assertEquals(
            listOf("operations/mkdir", "operations/movefile", "operations/deletefile", "operations/rmdir"),
            rpc.calls.map { it.first },
        )
        assertEquals("d", rpc.calls[0].second.getString("remote"))
        assertEquals("a.txt", rpc.calls[1].second.getString("srcRemote"))
        assertEquals("b.txt", rpc.calls[1].second.getString("dstRemote"))
    }

    @Test
    fun non2xxAndThrowablesAreFailures() {
        assertFalse(GomobileWriteBridge(FakeRpc(status = 500)).deleteFile("probe", "x"))
        assertFalse(GomobileWriteBridge(FakeRpc(boom = true)).createDirectory("probe", "d"))
        assertFalse(GomobileWriteBridge(FakeRpc()).upload("probe", "x", File("x")))
    }
}
