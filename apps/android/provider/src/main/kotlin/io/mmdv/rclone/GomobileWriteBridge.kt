package io.mmdv.rclone

import org.json.JSONObject
import java.io.File

/**
 * [WriteBridge] over the in-process Go engine.
 *
 * Content writes stage locally and then `operations/copyfile` from the local
 * staging directory into the remote: the AAR exposes a JSON RC call, not
 * multipart, so `operations/uploadfile` is not reachable from Kotlin.
 * Metadata uses `operations/mkdir|movefile|deletefile|rmdir` (the fork
 * registers them; `rc/list` observed 2026-12-19). A non-2xx answer or a
 * throwable is always `false`, never a swallowed success.
 */
class GomobileWriteBridge(private val rpc: RcloneRpc = GomobileRpc()) : WriteBridge {
    override fun createDirectory(remote: String, path: String): Boolean =
        ok("operations/mkdir", JSONObject().put("fs", qualifiedFs(remote)).put("remote", path))

    override fun upload(remote: String, path: String, source: File): Boolean {
        val parent = source.parentFile ?: return false
        return ok(
            "operations/copyfile",
            JSONObject()
                .put("srcFs", parent.absolutePath)
                .put("srcRemote", source.name)
                .put("dstFs", qualifiedFs(remote))
                .put("dstRemote", path),
        )
    }

    override fun move(remote: String, from: String, to: String): Boolean =
        ok(
            "operations/movefile",
            JSONObject()
                .put("srcFs", qualifiedFs(remote))
                .put("srcRemote", from)
                .put("dstFs", qualifiedFs(remote))
                .put("dstRemote", to),
        )

    override fun deleteFile(remote: String, path: String): Boolean =
        ok("operations/deletefile", JSONObject().put("fs", qualifiedFs(remote)).put("remote", path))

    override fun deleteDirectory(remote: String, path: String): Boolean =
        ok("operations/rmdir", JSONObject().put("fs", qualifiedFs(remote)).put("remote", path))

    private fun ok(method: String, params: JSONObject): Boolean =
        try {
            rpc.call(method, params.toString()).status in 200..299
        } catch (_: Throwable) {
            false
        }
}
