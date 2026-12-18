package io.mmdv.rclone

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File

@RunWith(AndroidJUnit4::class)
class GomobileStatusBridgeInstrumentedTest {
    @Test
    fun readsARealFileThroughTheGoEngine() {
        val context = ApplicationProvider.getApplicationContext<Context>()
        val payload = "librclone byte path".encodeToByteArray()
        File(context.cacheDir, "bridge-probe.txt").writeBytes(payload)

        val rpc = GomobileRpc()
        val created = rpc.call(
            "config/create",
            """{"name":"bridgeprobe","type":"local","parameters":{"root":"${context.cacheDir.absolutePath}"}}""",
        )
        assertEquals(200, created.status)
        try {
            val listed = rpc.call("operations/list", """{"fs":"bridgeprobe:","remote":""}""")
            println("DEBUG LIST status=${listed.status} out=${listed.output}")
            val bridge = GomobileStatusBridge(rpc)
            assertEquals(
                "list=${listed.status}:${listed.output}",
                payload.size.toLong(),
                bridge.size("bridgeprobe", "bridge-probe.txt"),
            )
            assertArrayEquals(payload, bridge.read("bridgeprobe", "bridge-probe.txt", 0, payload.size))
        } finally {
            rpc.call("config/delete", """{"name":"bridgeprobe"}""")
        }
    }
}
