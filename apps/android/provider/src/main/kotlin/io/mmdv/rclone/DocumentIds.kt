package io.mmdv.rclone

import java.net.URLDecoder
import java.net.URLEncoder

/**
 * Stable document ids for the SAF provider: `<remote>|<url-encoded path>`.
 *
 * The remote name is validated against rclone's remote-name charset and the
 * decoded path is confined to the remote root: no absolute path, no `..`, no
 * NUL and no empty segments. Decoding is fail-closed (returns `null`).
 */
object DocumentIds {
    private const val SEPARATOR = '|'
    private val REMOTE = Regex("[A-Za-z0-9._-]+")

    fun encode(remote: String, path: String): String {
        require(REMOTE.matches(remote)) { "invalid remote name" }
        return remote + SEPARATOR + URLEncoder.encode(normalize(path), Charsets.UTF_8.name())
    }

    fun decode(id: String): Pair<String, String>? {
        val index = id.indexOf(SEPARATOR)
        if (index <= 0) return null
        val remote = id.substring(0, index)
        if (!REMOTE.matches(remote)) return null
        val path = try {
            URLDecoder.decode(id.substring(index + 1), Charsets.UTF_8.name())
        } catch (_: IllegalArgumentException) {
            return null
        }
        return try {
            remote to normalize(path)
        } catch (_: IllegalArgumentException) {
            null
        }
    }

    /** Confines a relative path to its root. */
    private fun normalize(path: String): String {
        require(!path.startsWith("/")) { "absolute path" }
        require(!path.contains('\u0000')) { "nul byte" }
        val trimmed = path.trim('/')
        if (trimmed.isEmpty()) return ""
        val segments = trimmed.split('/')
        require(segments.none { it.isEmpty() || it == "." || it == ".." }) { "unsafe segment" }
        return segments.joinToString("/")
    }
}
