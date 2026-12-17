package io.mmdv.rclone

import android.provider.DocumentsContract.Document

/** One SAF document row, independent of Android cursors. */
data class DocumentEntry(
    val documentId: String,
    val displayName: String,
    val mimeType: String,
    val summary: String?,
    val stateKey: String?,
    val percentage: Int?,
    val partial: Boolean,
)

/**
 * Builds SAF rows from the status bridge data. Pure Kotlin (the only Android
 * reference is the compile-time `MIME_TYPE_DIR` constant), so it is unit
 * tested on the JVM.
 */
object DocumentEntries {
    /** Remotes this contract can expose; anything else is skipped, not fatal. */
    fun usableRemotes(remotes: List<String>): List<String> = remotes.filter(DocumentIds::isValidRemote)

    fun root(remote: String): DocumentEntry = document(
        remote = remote,
        path = "",
        isDirectory = true,
        status = null,
    )

    fun document(
        remote: String,
        path: String,
        isDirectory: Boolean,
        status: SafStatus?,
    ): DocumentEntry {
        val state = status?.state
        return DocumentEntry(
            documentId = DocumentIds.encode(remote, path),
            displayName = path.substringAfterLast('/').ifEmpty { remote },
            mimeType = if (isDirectory) Document.MIME_TYPE_DIR else "application/octet-stream",
            summary = status?.let(::summary),
            stateKey = state?.key,
            percentage = status?.percentage,
            partial = !isDirectory && state == CanonicalState.PARTIAL,
        )
    }

    private fun summary(status: SafStatus): String =
        status.percentage?.let { "${status.state.key} $it%" } ?: status.state.key
}
