package io.mmdv.rclone

/** One child reported by the status core for a SAF parent. */
data class RemoteChild(val path: String, val isDirectory: Boolean)

/**
 * Port between the SAF provider and the status/byte source.
 *
 * Implementations read the same source the panel uses; they never query
 * rclone directly and never keep operational state of their own. The JNI or
 * gomobile implementation is still pending; [UnavailableStatusBridge] is the
 * honest degraded default.
 */
interface StatusBridge {
    /** Remotes configured in rclone, used as SAF roots. */
    fun remotes(): List<String>

    /** Current status for one path, or `null` when the source cannot answer. */
    fun status(remote: String, path: String): SafStatus?

    /** Whether the path is a directory, or `null` when unknown. */
    fun isDirectory(remote: String, path: String): Boolean?

    /** Children of a directory (empty for a file, a missing path or no source). */
    fun children(remote: String, path: String): List<RemoteChild>

    /** Size in bytes, or `null` when the source cannot answer. */
    fun size(remote: String, path: String): Long?

    /**
     * Up to [size] bytes of the **local copy** at [offset], or `null` when
     * unavailable. A bridge must never serve remote bytes for a state admitted
     * by `hasLocalBytes`.
     */
    fun read(remote: String, path: String, offset: Long, size: Int): ByteArray?
}

object UnavailableStatusBridge : StatusBridge {
    override fun remotes(): List<String> = emptyList()

    override fun status(remote: String, path: String): SafStatus? = null

    override fun isDirectory(remote: String, path: String): Boolean? = null

    override fun children(remote: String, path: String): List<RemoteChild> = emptyList()

    override fun size(remote: String, path: String): Long? = null

    override fun read(remote: String, path: String, offset: Long, size: Int): ByteArray? = null
}
