package io.mmdv.rclone

/** Splits one SAF read into bridge-sized chunks. */
object OpenChunks {
    /** `operations/getfile` returns at most 2 MiB per call. */
    const val MAX_CHUNK = 2 * 1024 * 1024

    data class Chunk(val offset: Long, val size: Int)

    /**
     * Chunks of at most [MAX_CHUNK] covering `[offset, offset + requested)`
     * clamped to [totalSize]. Empty for an invalid range or beyond EOF.
     */
    fun readPlan(offset: Long, requested: Int, totalSize: Long): List<Chunk> {
        if (offset < 0 || requested <= 0 || totalSize < 0 || offset >= totalSize) return emptyList()
        var remaining = minOf(requested.toLong(), totalSize - offset)
        var at = offset
        val plan = mutableListOf<Chunk>()
        while (remaining > 0) {
            val size = minOf(remaining, MAX_CHUNK.toLong()).toInt()
            plan += Chunk(at, size)
            at += size
            remaining -= size
        }
        return plan
    }
}
