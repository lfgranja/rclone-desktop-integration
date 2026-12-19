package io.mmdv.rclone

import java.io.File
import java.io.IOException
import java.io.OutputStream
import java.util.concurrent.ConcurrentHashMap

/**
 * One in-flight SAF write per document, staged on private storage.
 *
 * The destination is only touched by [Session.commit], after the whole
 * content was written and the engine upload succeeded. A failed or cancelled
 * write deletes the staging file and leaves the destination as it was
 * (fail-closed). A second write to the same document is refused
 * ([begin] returns `null`), never interleaved.
 */
class StagedWrite(
    private val stagingDir: File,
    private val bridge: WriteBridge,
) {
    private val active = ConcurrentHashMap<String, Session>()

    /** Canonical status of an in-flight write, for the SAF status columns. */
    fun statusOf(documentId: String): SafStatus? =
        if (active.containsKey(documentId)) SafStatus(CanonicalState.PENDING_UPLOAD, null) else null

    /** Starts a session, or `null` when staging is unavailable or the document is busy. */
    fun begin(documentId: String, remote: String, path: String): Session? {
        if (!stagingDir.isDirectory && !stagingDir.mkdirs()) return null
        val staging = try {
            File.createTempFile("saf-write-", ".part", stagingDir)
        } catch (_: IOException) {
            return null
        }
        val session = try {
            Session(remote, path, staging, bridge) { done -> active.remove(documentId, done) }
        } catch (_: IOException) {
            staging.delete()
            return null
        }
        if (active.putIfAbsent(documentId, session) != null) {
            session.cancel()
            return null
        }
        return session
    }

    /** One staged write; [commit] uploads, [cancel] discards, both exactly once. */
    class Session internal constructor(
        private val remote: String,
        private val path: String,
        private val staging: File,
        private val bridge: WriteBridge,
        private val onDone: (Session) -> Unit,
    ) {
        val output: OutputStream = staging.outputStream()
        private var closed = false

        /** Uploads the staged content; `false` leaves the destination untouched. */
        @Synchronized
        fun commit(): Boolean {
            if (closed) return false
            closed = true
            try {
                output.close()
            } catch (_: IOException) {
                // A failing close still lets the upload decide the outcome.
            }
            val uploaded = try {
                bridge.upload(remote, path, staging)
            } catch (_: Throwable) {
                false
            }
            staging.delete()
            onDone(this)
            return uploaded
        }

        /** Discards the staged content; the destination is never touched. */
        @Synchronized
        fun cancel() {
            if (closed) return
            closed = true
            try {
                output.close()
            } catch (_: IOException) {
                // Discarding: nothing to report.
            }
            staging.delete()
            onDone(this)
        }
    }
}
