package io.mmdv.rclone

import org.json.JSONException
import org.json.JSONObject

/**
 * [StatusBridge] over the in-process Go engine.
 *
 * Bytes and directory listings come from rclone RPC; [size] reads the parent
 * listing because the engine exposes no stat RC method. Nothing is cached.
 */
class GomobileStatusBridge(private val rpc: RcloneRpc = GomobileRpc()) : StatusBridge {
    private val delegate = RcloneStatusBridge(rpc)

    override fun remotes(): List<String> = delegate.remotes()

    override fun status(remote: String, path: String): SafStatus? = delegate.status(remote, path)

    override fun isDirectory(remote: String, path: String): Boolean? = null

    override fun children(remote: String, path: String): List<RemoteChild> = delegate.children(remote, path)

    override fun size(remote: String, path: String): Long? {
        val parent = path.substringBeforeLast('/', "")
        val name = path.substringAfterLast('/')
        if (name.isEmpty()) return null
        val params = JSONObject().put("fs", fs(remote)).put("remote", parent)
        val result = rpc.call("operations/list", params.toString())
        if (result.status !in 200..299) return null
        val list = try {
            JSONObject(result.output).optJSONArray("list")
        } catch (_: JSONException) {
            null
        } ?: return null
        for (index in 0 until list.length()) {
            val item = list.optJSONObject(index) ?: continue
            if (item.optString("Name") == name) return item.optLong("Size")
        }
        return null
    }

    override fun read(remote: String, path: String, offset: Long, size: Int): ByteArray? =
        delegate.read(remote, path, offset, size)

    private fun fs(remote: String): String = if (remote.contains(':')) remote else "$remote:"
}
