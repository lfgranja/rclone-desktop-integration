package io.mmdv.rclone

import java.io.File

/**
 * Port for SAF mutations over the engine.
 *
 * Implementations never keep credentials or operational state: each call is
 * one rclone RC request. `false` means the mutation did not happen
 * (fail-closed) and is never reported as success.
 */
interface WriteBridge {
    fun createDirectory(remote: String, path: String): Boolean

    fun upload(remote: String, path: String, source: File): Boolean

    fun move(remote: String, from: String, to: String): Boolean

    fun deleteFile(remote: String, path: String): Boolean

    fun deleteDirectory(remote: String, path: String): Boolean
}

/** Honest degraded default when the native engine is not packaged. */
object UnavailableWriteBridge : WriteBridge {
    override fun createDirectory(remote: String, path: String): Boolean = false

    override fun upload(remote: String, path: String, source: File): Boolean = false

    override fun move(remote: String, from: String, to: String): Boolean = false

    override fun deleteFile(remote: String, path: String): Boolean = false

    override fun deleteDirectory(remote: String, path: String): Boolean = false
}
