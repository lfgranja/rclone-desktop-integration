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
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException
import java.util.concurrent.atomic.AtomicBoolean

/**
 * SAF surface over the rclone remotes: read through [StatusBridge] and write
 * through [WriteBridge]/[StagedWrite] (both over the engine, never rclone
 * directly).
 *
 * Roots are one per remote, document ids are [DocumentIds]. Nothing here
 * mounts or elevates privileges. [openDocument] streams reads through the
 * bridge and fails closed when the bridge cannot answer size or bytes; it
 * does not require a VFS status (assessment `android-open-document-data-path`,
 * decision line 68). Write modes stage on private storage and only touch the
 * destination on success (spec 012).
 */
class RcloneDocumentsProvider : DocumentsProvider() {
    internal var bridge: StatusBridge = UnavailableStatusBridge
    internal var writeBridge: WriteBridge = UnavailableWriteBridge
    internal var stagedWrite: StagedWrite? = null

    override fun onCreate(): Boolean {
        // Real engine when the native library is packaged; the honest
        // degraded default remains when it is not (e.g. JVM unit tests).
        bridge = try {
            GomobileStatusBridge()
        } catch (_: LinkageError) {
            UnavailableStatusBridge
        }
        writeBridge = try {
            GomobileWriteBridge()
        } catch (_: LinkageError) {
            UnavailableWriteBridge
        }
        stagedWrite = context?.let { StagedWrite(File(it.cacheDir, "saf-writes"), writeBridge) }
        return true
    }

    override fun queryRoots(projection: Array<out String>?): Cursor {
        val cursor = MatrixCursor(projection?.map { it }?.toTypedArray() ?: ROOT_PROJECTION)
        for (remote in DocumentEntries.usableRemotes(bridge.remotes())) {
            val root = DocumentEntries.root(remote)
            cursor.newRow()
                .add(Root.COLUMN_ROOT_ID, remote)
                .add(Root.COLUMN_TITLE, root.displayName)
                .add(Root.COLUMN_FLAGS, rootFlags())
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
            status = stagedWrite?.statusOf(documentId) ?: bridge.status(remote, path),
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
        if (mode == "w" || mode == "wt") return openDocumentForWrite(documentId, signal)
        if (mode != "r") throw FileNotFoundException("mode not supported")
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

    override fun createDocument(
        parentDocumentId: String,
        mimeType: String,
        displayName: String,
    ): String {
        val (remote, parent) = DocumentIds.decode(parentDocumentId)
            ?: throw FileNotFoundException(parentDocumentId)
        val name = validName(displayName) ?: throw IllegalArgumentException("invalid display name")
        val path = if (parent.isEmpty()) name else "$parent/$name"
        val documentId = DocumentIds.encode(remote, path)
        val created = if (mimeType == Document.MIME_TYPE_DIR) {
            writeBridge.createDirectory(remote, path)
        } else {
            val session = stagedWrite?.begin(documentId, remote, path)
                ?: throw FileNotFoundException("write unavailable or document busy")
            session.commit()
        }
        if (!created) throw FileNotFoundException("create failed")
        return documentId
    }

    override fun deleteDocument(documentId: String) {
        val (remote, path) = DocumentIds.decode(documentId) ?: throw FileNotFoundException(documentId)
        if (path.isEmpty()) throw FileNotFoundException("root")
        if (stagedWrite?.statusOf(documentId) != null) throw FileNotFoundException("document busy")
        val deleted = if (bridge.isDirectory(remote, path) == true) {
            writeBridge.deleteDirectory(remote, path)
        } else {
            writeBridge.deleteFile(remote, path)
        }
        if (!deleted) throw FileNotFoundException("delete failed")
    }

    override fun renameDocument(documentId: String, displayName: String): String {
        val (remote, path) = DocumentIds.decode(documentId) ?: throw FileNotFoundException(documentId)
        if (path.isEmpty()) throw FileNotFoundException("root")
        if (stagedWrite?.statusOf(documentId) != null) throw FileNotFoundException("document busy")
        if (bridge.isDirectory(remote, path) == true) throw FileNotFoundException("directory rename not supported")
        val name = validName(displayName) ?: throw IllegalArgumentException("invalid display name")
        val parent = path.substringBeforeLast('/', "")
        val target = if (parent.isEmpty()) name else "$parent/$name"
        if (!writeBridge.move(remote, path, target)) throw FileNotFoundException("rename failed")
        return DocumentIds.encode(remote, target)
    }

    override fun isChildDocument(parentDocumentId: String, documentId: String): Boolean {
        val parent = DocumentIds.decode(parentDocumentId) ?: return false
        val child = DocumentIds.decode(documentId) ?: return false
        if (parent.first != child.first) return false
        val parentPath = parent.second
        val childPath = child.second
        return if (parentPath.isEmpty()) childPath.isNotEmpty() else childPath.startsWith("$parentPath/")
    }

    private fun openDocumentForWrite(
        documentId: String,
        signal: CancellationSignal?,
    ): ParcelFileDescriptor {
        val (remote, path) = DocumentIds.decode(documentId) ?: throw FileNotFoundException(documentId)
        if (path.isEmpty() || bridge.isDirectory(remote, path) == true) {
            throw FileNotFoundException("directory")
        }
        val session = stagedWrite?.begin(documentId, remote, path)
            ?: throw FileNotFoundException("write unavailable or document busy")
        val pipe = ParcelFileDescriptor.createPipe()
        val reader = pipe[0]
        val writer = pipe[1]
        val cancelled = AtomicBoolean(false)
        signal?.setOnCancelListener {
            cancelled.set(true)
            session.cancel()
            try {
                reader.close()
            } catch (_: IOException) {
                // The reader may already be closed by the worker.
            }
        }
        Thread({
            val committed = try {
                val copied = ParcelFileDescriptor.AutoCloseInputStream(reader).use { input ->
                    input.copyTo(session.output)
                }
                // An FD closed without a single byte never truncates the
                // destination (spec 012 edge case); a cancelled write never
                // commits partial content.
                !cancelled.get() && copied > 0L && session.commit()
            } catch (_: Throwable) {
                false
            }
            if (!committed) session.cancel()
        }, "saf-write").start()
        return writer
    }

    private fun validName(name: String): String? {
        if (name.isEmpty() || name == "." || name == "..") return null
        if (name.contains('/') || name.contains('\u0000')) return null
        return name
    }

    private fun canWrite(): Boolean = writeBridge !== UnavailableWriteBridge && stagedWrite != null

    private fun entryFlags(entry: DocumentEntry): Int {
        var flags = if (entry.partial) Document.FLAG_PARTIAL else 0
        if (!canWrite()) return flags
        val isRoot = DocumentIds.decode(entry.documentId)?.second?.isEmpty() ?: true
        if (entry.mimeType == Document.MIME_TYPE_DIR) flags = flags or Document.FLAG_DIR_SUPPORTS_CREATE
        if (!isRoot) {
            flags = flags or Document.FLAG_SUPPORTS_DELETE
            // movefile is file-only: a directory is never advertised as renamable.
            if (entry.mimeType != Document.MIME_TYPE_DIR) {
                flags = flags or Document.FLAG_SUPPORTS_RENAME or Document.FLAG_SUPPORTS_WRITE
            }
        }
        return flags
    }

    private fun rootFlags(): Int =
        Root.FLAG_LOCAL_ONLY or (if (canWrite()) Root.FLAG_SUPPORTS_CREATE else 0)

    private fun cursorOf(projection: Array<out String>?, entries: List<DocumentEntry>): Cursor {
        val cursor = MatrixCursor(projection?.map { it }?.toTypedArray() ?: DOCUMENT_PROJECTION)
        for (entry in entries) {
            cursor.newRow()
                .add(Document.COLUMN_DOCUMENT_ID, entry.documentId)
                .add(Document.COLUMN_DISPLAY_NAME, entry.displayName)
                .add(Document.COLUMN_MIME_TYPE, entry.mimeType)
                .add(Document.COLUMN_FLAGS, entryFlags(entry))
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
