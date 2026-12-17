package io.mmdv.rclone

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class RcloneStatusBridgeTest {
    private class FakeRpc(private val handler: (String, String) -> RpcResult) : RcloneRpc {
        val calls = mutableListOf<Pair<String, String>>()

        override fun call(method: String, params: String): RpcResult {
            calls += method to params
            return handler(method, params)
        }
    }

    private fun bridge(handler: (String, String) -> RpcResult) = RcloneStatusBridge(FakeRpc(handler))

    @Test
    fun remotesNormalizeTheTrailingColon() {
        val status = bridge { _, _ -> RpcResult("""{"remotes":["gdrive:","onedrive:"]}""", 200) }
        assertEquals(listOf("gdrive", "onedrive"), status.remotes())
    }

    @Test
    fun statusMapsTheForkVocabulary() {
        val status = bridge { _, _ ->
            RpcResult("""{"statuses":[{"path":"/x","local":"not_held","upload":"not_tracked","bytes":{"total_held":0,"total_size":18,"unbroken_run":0}}]}""", 200)
        }
        assertEquals(SafStatus(CanonicalState.REMOTE_ONLY, null), status.status("gdrive", "x"))
    }

    @Test
    fun uploadingCarriesThePercentage() {
        val status = bridge { _, _ ->
            RpcResult("""{"statuses":[{"path":"/x","local":"partly_held","upload":"uploading","bytes":{"total_held":25,"total_size":100}}]}""", 200)
        }
        assertEquals(SafStatus(CanonicalState.UPLOADING, 25), status.status("gdrive", "x"))
    }

    @Test
    fun outsideAnyMountIsUnmanaged() {
        val status = bridge { _, _ ->
            RpcResult("""{"statuses":[{"path":"/x","error":{"code":"outside_any_mount","message":"no"}}]}""", 200)
        }
        assertEquals(SafStatus(CanonicalState.UNMANAGED, null), status.status("gdrive", "x"))
    }

    @Test
    fun readDecodesBase64AndSendsTheRange() {
        val fake = FakeRpc { _, _ -> RpcResult("""{"result":"aGVsbG8="}""", 200) }
        val status = RcloneStatusBridge(fake)
        assertEquals("hello", status.read("gdrive", "x", 10, 5)?.decodeToString())
        val params = fake.calls.single().second
        assertEquals(true, params.contains("\"offset\":10"))
        assertEquals(true, params.contains("\"count\":5"))
        assertEquals(true, params.contains("\"base64\":true"))
        assertEquals(true, params.contains("\"fs\":\"gdrive:\""))
    }

    @Test
    fun pendingUploadCarriesNoPercentage() {
        val status = bridge { _, _ ->
            RpcResult("""{"statuses":[{"path":"/x","local":"fully_held","upload":"awaiting_upload","bytes":{"total_held":100,"total_size":100}}]}""", 200)
        }
        assertEquals(SafStatus(CanonicalState.PENDING_UPLOAD, null), status.status("gdrive", "x"))
    }

    @Test
    fun malformedJsonAndBase64Degrade() {
        val status = bridge { _, _ -> RpcResult("not json", 200) }
        assertEquals(emptyList<String>(), status.remotes())
        assertNull(status.status("gdrive", "x"))
        assertNull(status.children("gdrive", "x").firstOrNull())
        val badBase64 = bridge { _, _ -> RpcResult("""{"result":"%%%" }""", 200) }
        assertNull(badBase64.read("gdrive", "x", 0, 4))
    }

    @Test
    fun failedCallDegradesToNull() {
        val status = bridge { _, _ -> RpcResult("""{"error":"boom"}""", 500) }
        assertNull(status.read("gdrive", "x", 0, 4))
        assertNull(status.status("gdrive", "x"))
        assertEquals(emptyList<String>(), status.remotes())
    }

    @Test
    fun childrenComeFromOperationsList() {
        val status = bridge { _, _ ->
            RpcResult("""{"list":[{"Path":"dir/a.txt","IsDir":false},{"Path":"dir/sub","IsDir":true}]}""", 200)
        }
        assertEquals(
            listOf(RemoteChild("dir/a.txt", false), RemoteChild("dir/sub", true)),
            status.children("gdrive", "dir"),
        )
    }

    @Test
    fun sizeComesFromTheStatusBytes() {
        val status = bridge { _, _ ->
            RpcResult("""{"statuses":[{"path":"/x","local":"fully_held","upload":"not_tracked","bytes":{"total_size":42}}]}""", 200)
        }
        assertEquals(42L, status.size("gdrive", "x"))
    }
}
