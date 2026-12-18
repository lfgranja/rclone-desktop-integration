package io.mmdv.rclone

import org.json.JSONArray
import org.json.JSONObject
import java.util.Base64

/** Result of one rclone RC call. */
data class RpcResult(val output: String, val status: Int)

/**
 * Minimal RC surface. The app implements it over the in-process librclone
 * binding; tests use a fake, so no native library is loaded on the JVM.
 */
interface RcloneRpc {
    fun call(method: String, params: String): RpcResult
}

/**
 * rclone parses a colonless `fs` as a local path, so qualify bare remote
 * names with `:`. Strings that already carry a colon (`name:`, `name:/subdir`,
 * on-the-fly `:local:/path`) pass through unchanged. The SAF provider's
 * [DocumentIds] gate already restricts remote names, so passthrough is only
 * reachable by direct bridge callers (such as tests).
 */
internal fun qualifiedFs(remote: String): String =
    if (remote.contains(':')) remote else "$remote:"

/**
 * [StatusBridge] over the in-process rclone RC.
 *
 * Every value comes from rclone itself; nothing is cached here. [read] serves
 * the local copy through `operations/getfile`, as the provider contract
 * requires.
 */
class RcloneStatusBridge(private val rpc: RcloneRpc) : StatusBridge {
    override fun remotes(): List<String> =
        strings("config/listremotes", "{}", "remotes").map { it.removeSuffix(":") }

    override fun status(remote: String, path: String): SafStatus? {
        val entry = objects("vfs/file-status", paths(path), "statuses").firstOrNull() ?: return null
        entry.optJSONObject("error")?.let { error ->
            val state = if (error.optString("code") == "outside_any_mount") {
                CanonicalState.UNMANAGED
            } else {
                CanonicalState.UNAVAILABLE
            }
            return SafStatus(state, null)
        }
        val state = stateOf(entry.optString("local"), entry.optString("upload"))
        return SafStatus(state, percentage(entry.optJSONObject("bytes"), state))
    }

    override fun isDirectory(remote: String, path: String): Boolean? = null

    override fun children(remote: String, path: String): List<RemoteChild> =
        objects(
            "operations/list",
            JSONObject().put("fs", fs(remote)).put("remote", path),
            "list",
        ).mapNotNull { item ->
            val child = item.optString("Path").trim('/')
            if (child.isEmpty()) null else RemoteChild(child, item.optBoolean("IsDir"))
        }

    override fun size(remote: String, path: String): Long? =
        objects("vfs/file-status", paths(path), "statuses")
            .firstOrNull()
            ?.optJSONObject("bytes")
            ?.let { number(it, "total_size") }

    override fun read(remote: String, path: String, offset: Long, size: Int): ByteArray? {
        if (size <= 0) return ByteArray(0)
        val params = JSONObject()
            .put("fs", fs(remote))
            .put("remote", path)
            .put("offset", offset)
            .put("count", size)
            .put("base64", true)
        val output = call("operations/getfile", params.toString()) ?: return null
        val encoded = parse(output)?.optString("result") ?: return null
        return try {
            Base64.getDecoder().decode(encoded)
        } catch (_: IllegalArgumentException) {
            null
        }
    }

    private fun paths(path: String): JSONObject =
        JSONObject().put("paths", JSONArray().put(path))

    /** rclone parses a colonless `fs` as a local path, so qualify it. */
    private fun fs(remote: String): String = qualifiedFs(remote)

    private fun strings(method: String, params: String, key: String): List<String> {
        val output = call(method, params) ?: return emptyList()
        val array = parse(output)?.optJSONArray(key) ?: return emptyList()
        return (0 until array.length()).mapNotNull { array.optString(it).takeIf(String::isNotEmpty) }
    }

    private fun objects(method: String, params: JSONObject, key: String): List<JSONObject> {
        val output = call(method, params.toString()) ?: return emptyList()
        val array = parse(output)?.optJSONArray(key) ?: return emptyList()
        return (0 until array.length()).mapNotNull { array.optJSONObject(it) }
    }

    private fun call(method: String, params: String): String? {
        val result = rpc.call(method, params)
        return result.output.takeIf { result.status in 200..299 }
    }

    private fun stateOf(local: String, upload: String): CanonicalState = when (upload) {
        "uploading" -> CanonicalState.UPLOADING
        "awaiting_upload" -> CanonicalState.PENDING_UPLOAD
        "upload_failed" -> CanonicalState.ERROR
        else -> when (local) {
            "fully_held" -> CanonicalState.LOCAL_AVAILABLE
            "partly_held" -> CanonicalState.PARTIAL
            "download_failed" -> CanonicalState.ERROR
            "not_held" -> CanonicalState.REMOTE_ONLY
            else -> CanonicalState.UNAVAILABLE
        }
    }

    private fun percentage(bytes: JSONObject?, state: CanonicalState): Int? {
        if (state != CanonicalState.UPLOADING) return null
        val size = number(bytes, "total_size") ?: return null
        if (size <= 0) return null
        val held = (number(bytes, "total_held") ?: 0).coerceIn(0, size)
        return (held * 100 / size).toInt().coerceIn(0, 100)
    }

    private fun parse(output: String): JSONObject? =
        try {
            JSONObject(output)
        } catch (_: org.json.JSONException) {
            null
        }

    private fun number(obj: JSONObject?, key: String): Long? =
        (obj?.opt(key) as? Number)?.toLong()
}
