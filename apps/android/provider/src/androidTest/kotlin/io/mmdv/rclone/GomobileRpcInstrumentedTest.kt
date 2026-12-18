package io.mmdv.rclone

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class GomobileRpcInstrumentedTest {
    @Test
    fun librcloneLoadsAndAnswersRpc() {
        val result = GomobileRpc().call("config/listremotes", "{}")
        assertEquals(200, result.status)
        assertTrue(result.output.contains("remotes"))
    }
}
