package io.mmdv.rclone

/**
 * Canonical states, mirroring the Rust domain (`CanonicalState`).
 *
 * The SAF keys are owned here, not by the rclone RC contract vocabulary.
 */
enum class CanonicalState(val key: String) {
    LOCAL_AVAILABLE("local_available"),
    REMOTE_ONLY("remote_only"),
    PARTIAL("partial"),
    PENDING_UPLOAD("pending_upload"),
    UPLOADING("uploading"),
    ERROR("error"),
    UNAVAILABLE("unavailable"),
    DISCONNECTED("disconnected"),
    CACHE_RESTARTING("cache_restarting"),
    UNMANAGED("unmanaged");

    val isUpload: Boolean
        get() = this == PENDING_UPLOAD || this == UPLOADING

    /** Whether the document content is available locally. */
    val hasLocalBytes: Boolean
        get() = this == LOCAL_AVAILABLE || isUpload

    companion object {
        fun fromKey(key: String): CanonicalState? = entries.firstOrNull { it.key == key }
    }
}

/** One document's status as the provider exposes it. */
data class SafStatus(val state: CanonicalState, val percentage: Int?)

/**
 * Lossless encode/decode between canonical status and SAF columns.
 *
 * A percentage is kept only for upload states and inside `0..=100`; any other
 * pair normalizes to `null`, matching the Rust `PathStatus::with_observation`.
 */
object SafStatusMapper {
    fun encode(state: CanonicalState, percentage: Int?): SafStatus =
        SafStatus(state, percentage?.takeIf { state.isUpload && it in 0..100 })

    fun decode(key: String, percentage: Int?): SafStatus? {
        val state = CanonicalState.fromKey(key) ?: return null
        return SafStatus(state, percentage?.takeIf { state.isUpload && it in 0..100 })
    }
}
