package io.mmdv.rclone

import java.net.URLDecoder
import java.net.URLEncoder

/**
 * Stable document ids for the SAF provider: `<remote>|<url-encoded path>`.
 *
 * The remote name is a deliberately conservative subset of rclone's names
 * (`[A-Za-z0-9._-]`, excluding `.` and `..`) and the decoded path is confined
 * to the remote root: no absolute path, no `..`, `.`, empty segment or NUL.
 * Decoding is fail-closed (`null`) and only accepts ids [encode] could have
 * produced, so aliasing (`+` vs `%20`) and invalid UTF-8 percent sequences are
 * rejected instead of silently collapsed.
 */
object DocumentIds {
    private const val SEPARATOR = '|'
    private val REMOTE = Regex("[A-Za-z0-9._-]+")

    /** Whether [remote] is in the conservative charset this contract exposes. */
    fun isValidRemote(remote: String): Boolean =
        REMOTE.matches(remote) && remote != "." && remote != ".."

    fun encode(remote: String, path: String): String {
        require(isValidRemote(remote)) { "invalid remote name" }
        return remote + SEPARATOR + URLEncoder.encode(normalize(path), Charsets.UTF_8.name())
    }

    fun decode(id: String): Pair<String, String>? {
        val index = id.indexOf(SEPARATOR)
        if (index <= 0) return null
        val remote = id.substring(0, index)
        if (!isValidRemote(remote)) return null
        val encoded = id.substring(index + 1)
        val path = try {
            URLDecoder.decode(encoded, Charsets.UTF_8.name())
        } catch (_: IllegalArgumentException) {
            return null
        }
        val normalized = try {
            normalize(path)
        } catch (_: IllegalArgumentException) {
            return null
        }
        // Canonical check: distinct ids that URLDecoder maps to one path, and
        // invalid UTF-8 bytes it replaces with U+FFFD, are rejected here.
        if (URLEncoder.encode(normalized, Charsets.UTF_8.name()) != encoded) return null
        return remote to normalized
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
