package io.mmdv.rclone

import org.junit.Assert.assertEquals
import org.junit.Test

class OpenChunksTest {
    @Test
    fun rejectsInvalidRanges() {
        assertEquals(emptyList<OpenChunks.Chunk>(), OpenChunks.readPlan(-1, 10, 100))
        assertEquals(emptyList<OpenChunks.Chunk>(), OpenChunks.readPlan(0, 0, 100))
        assertEquals(emptyList<OpenChunks.Chunk>(), OpenChunks.readPlan(100, 10, 100))
        assertEquals(emptyList<OpenChunks.Chunk>(), OpenChunks.readPlan(0, 10, -1))
    }

    @Test
    fun oneChunkWhenSmall() {
        assertEquals(listOf(OpenChunks.Chunk(10, 20)), OpenChunks.readPlan(10, 20, 100))
    }

    @Test
    fun clampsToTheEndOfFile() {
        assertEquals(listOf(OpenChunks.Chunk(90, 10)), OpenChunks.readPlan(90, 50, 100))
    }

    @Test
    fun copyChunkRespectsBufferAndRequest() {
        val data = ByteArray(8)
        assertEquals(4, OpenChunks.copyChunk(data, 0, ByteArray(8) { 1 }, requested = 4))
        assertEquals(4, OpenChunks.copyChunk(data, 4, ByteArray(8) { 2 }, requested = 8))
        assertEquals(0, OpenChunks.copyChunk(data, 8, ByteArray(8), requested = 4))
        assertEquals(0, OpenChunks.copyChunk(data, 0, ByteArray(0), requested = 4))
    }

    @Test
    fun splitsAtTheTwoMiBCap() {
        val total = 5L * 1024 * 1024
        val plan = OpenChunks.readPlan(0, total.toInt(), total)
        assertEquals(
            listOf(OpenChunks.MAX_CHUNK, OpenChunks.MAX_CHUNK, 1024 * 1024),
            plan.map { it.size },
        )
        assertEquals(0L, plan.first().offset)
        assertEquals(2L * OpenChunks.MAX_CHUNK, plan.last().offset)
    }
}
