package io.mmdv.rclone

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SafStatusMapperTest {
    @Test
    fun keysAreUniqueAndCoverEveryState() {
        assertEquals(CanonicalState.entries.size, CanonicalState.entries.map { it.key }.toSet().size)
    }

    @Test
    fun validPairsRoundTrip() {
        for (state in CanonicalState.entries) {
            for (percentage in 0..100) {
                val input = if (state.isUpload) percentage else null
                val encoded = SafStatusMapper.encode(state, input)
                assertEquals(
                    SafStatus(state, input),
                    SafStatusMapper.decode(encoded.state.key, encoded.percentage),
                )
            }
        }
    }

    @Test
    fun invalidPercentageIsDropped() {
        assertEquals(SafStatus(CanonicalState.PARTIAL, null), SafStatusMapper.encode(CanonicalState.PARTIAL, 50))
        assertEquals(SafStatus(CanonicalState.UPLOADING, null), SafStatusMapper.encode(CanonicalState.UPLOADING, 101))
    }

    @Test
    fun unknownKeyIsRejected() {
        assertNull(SafStatusMapper.decode("not_a_state", null))
    }

    @Test
    fun localBytesOnlyForHeldStates() {
        val withBytes = CanonicalState.entries.filter { it.hasLocalBytes }.toSet()
        assertEquals(
            setOf(CanonicalState.LOCAL_AVAILABLE, CanonicalState.PENDING_UPLOAD, CanonicalState.UPLOADING),
            withBytes,
        )
    }

    @Test
    fun validPairCountIs212() {
        val count = CanonicalState.entries.sumOf { if (it.isUpload) 102L else 1L }
        assertEquals(212L, count)
    }
}
