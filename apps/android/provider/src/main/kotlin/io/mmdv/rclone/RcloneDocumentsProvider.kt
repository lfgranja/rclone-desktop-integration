package io.mmdv.rclone

import android.database.Cursor
import android.database.MatrixCursor
import android.os.CancellationSignal
import android.os.Handler
import android.os.HandlerThread
import android.os.ParcelFileDescriptor
import android.os.ProxyFileDescriptorCallback
import android.os.storage.StorageManager
import android.provider.DocumentsContract.Document
import android.provider.DocumentsContract.Root
import android.provider.DocumentsProvider
import android.system.ErrnoException
import android.system.OsConstants
import java.io.FileNotFoundException
import java.io.IOException

/**
 * Read-only SAF surface over the rclone remotes.
 *
 * Roots are one per remote, document ids are [DocumentIds] and every status
 * comes from [StatusBridge] (never from rclone directly). Nothing here mounts
 * or elevates privileges. [openDocument] streams through the bridge and fails
 * closed when the bridge cannot answer size or bytes; it does not require a
 * VFS status (assessment `android-open-document-data-path`, decision line 68:
 * opening must not depend on VFS state).
 */
class RcloneDocumentsProvider : DocumentsProvider() {
    internal var bridge: StatusBridge = UnavailableStatusBridge

    override fun onCreate(): Boolean {
        // Real engine when the native library is packaged; the honest
        // degraded default remains when it is not (e.g. JVM unit tests).
        bridge = try {
            GomobileStatusBridge()
        } catch (_: LinkageError) {
            UnavailableStatusBridge
        }
        return true
    }

    override fun queryRoots(projection: Array<out String>?): Cursor {
        val cursor = MatrixCursor(projection?.map { it }?.toTypedArray() ?: ROOT_PROJECTION)
        for (remote in DocumentEntries.usableRemotes(bridge.remotes())) {
            val root = DocumentEntries.root(remote)
            cursor.newRow()
                .add(Root.COLUMN_ROOT_ID, remote)
                .add(Root.COLUMN_TITLE, root.displayName)
                .add(Root.COLUMN_FLAGS, Root.FLAG_LOCAL_ONLY)
                .add(Root.COLUMN_MIME_TYPES, "*/*")
                .add(Root.COLUMN_AVAILABLE_BYTES, 0)
                .add(Root.COLUMN_DOCUMENT_ID, root.documentId)
        }
        return cursor
    }

    override fun queryDocument(documentId: String, projection: Array<out String>?): Cursor {
        val (remote, path) = DocumentIds.decode(documentId) ?: throw FileNotFoundException(documentId)
        val entry = DocumentEntries.document(
            remote = remote,
            path = path,
            isDirectory = bridge.isDirectory(remote, path) ?: path.isEmpty(),
            status = bridge.status(remote, path),
        )
        return cursorOf(projection, listOf(entry))
    }

    override fun queryChildDocuments(
        parentDocumentId: String,
        projection: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        val (remote, path) = DocumentIds.decode(parentDocumentId)
            ?: throw FileNotFoundException(parentDocumentId)
        val entries = bridge.children(remote, path).map { child ->
            DocumentEntries.document(
                remote = remote,
                path = child.path,
                isDirectory = child.isDirectory,
                status = bridge.status(remote, child.path),
            )
        }
        return cursorOf(projection, entries)
    }

    override fun openDocument(
        documentId: String,
        mode: String,
        signal: CancellationSignal?,
    ): ParcelFileDescriptor {
        if (mode != "r") throw FileNotFoundException("read-only provider")
        val (remote, path) = DocumentIds.decode(documentId) ?: throw FileNotFoundException(documentId)
        if (bridge.isDirectory(remote, path) == true) throw FileNotFoundException("directory")
        // Bytes come from the engine (`operations/getfile`), independent of
        // VFS status; fail closed only when size/bytes cannot be answered.
        val total = bridge.size(remote, path)?.takeIf { it >= 0 }
            ?: throw FileNotFoundException("size unavailable")
        val storage = context?.getSystemService(StorageManager::class.java)
            ?: throw FileNotFoundException("storage service unavailable")
        val thread = HandlerThread("saf-open").apply { start() }
        val callback = object : ProxyFileDescriptorCallback() {
            override fun onGetSize(): Long = total.coerceAtLeast(0)

            override fun onRead(offset: Long, size: Int, data: ByteArray): Int {
                var written = 0
                for (chunk in OpenChunks.readPlan(offset, size, total)) {
                    val requested = minOf(chunk.size, data.size - written)
                    if (requested <= 0) break
                    val bytes = bridge.read(remote, path, chunk.offset, requested)
                        ?: throw ErrnoException("onRead", OsConstants.EIO)
                    if (bytes.isEmpty()) throw ErrnoException("onRead", OsConstants.EIO)
                    val copy = OpenChunks.copyChunk(data, written, bytes, requested)
                    written += copy
                    if (copy < requested) break
                }
                return written
            }

            override fun onRelease() {
                thread.quitSafely()
            }
        }
        return try {
            storage.openProxyFileDescriptor(
                ParcelFileDescriptor.MODE_READ_ONLY,
                callback,
                Handler(thread.looper),
            )
        } catch (error: IOException) {
            thread.quitSafely()
            throw error
        }
    }

    private fun cursorOf(projection: Array<out String>?, entries: List<DocumentEntry>): Cursor {
        val cursor = MatrixCursor(projection?.map { it }?.toTypedArray() ?: DOCUMENT_PROJECTION)
        for (entry in entries) {
            cursor.newRow()
                .add(Document.COLUMN_DOCUMENT_ID, entry.documentId)
                .add(Document.COLUMN_DISPLAY_NAME, entry.displayName)
                .add(Document.COLUMN_MIME_TYPE, entry.mimeType)
                .add(Document.COLUMN_FLAGS, if (entry.partial) Document.FLAG_PARTIAL else 0)
                .add(Document.COLUMN_SUMMARY, entry.summary)
                .add(Document.COLUMN_LAST_MODIFIED, 0)
                .add(COLUMN_STATE, entry.stateKey)
                .add(COLUMN_PERCENTAGE, entry.percentage)
        }
        return cursor
    }

    private companion object {
        const val COLUMN_STATE = "mdmv_state"
        const val COLUMN_PERCENTAGE = "mdmv_percentage"

        val ROOT_PROJECTION = arrayOf(
            Root.COLUMN_ROOT_ID,
            Root.COLUMN_TITLE,
            Root.COLUMN_FLAGS,
            Root.COLUMN_MIME_TYPES,
            Root.COLUMN_AVAILABLE_BYTES,
            Root.COLUMN_DOCUMENT_ID,
        )
        val DOCUMENT_PROJECTION = arrayOf(
            Document.COLUMN_DOCUMENT_ID,
            Document.COLUMN_DISPLAY_NAME,
            Document.COLUMN_MIME_TYPE,
            Document.COLUMN_FLAGS,
            Document.COLUMN_SUMMARY,
            Document.COLUMN_LAST_MODIFIED,
            COLUMN_STATE,
            COLUMN_PERCENTAGE,
        )
    }
}
