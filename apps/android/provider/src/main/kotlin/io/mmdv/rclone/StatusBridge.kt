package io.mmdv.rclone

/**
 * Port between the SAF provider and the Rust status core.
 *
 * Implementations read the same `StatusSource` the panel uses; they never
 * query rclone directly and never keep operational state of their own. The
 * JNI implementation lands with the provider (T035/T036); [Unavailable] is
 * the honest degraded default.
 */
interface StatusBridge {
    /** Remotes configured in rclone, used as SAF roots. */
    fun remotes(): List<String>

    /** Current status for one path, or `null` when the source cannot answer. */
    fun status(remote: String, path: String): SafStatus?
}

object UnavailableStatusBridge : StatusBridge {
    override fun remotes(): List<String> = emptyList()

    override fun status(remote: String, path: String): SafStatus? = null
}
