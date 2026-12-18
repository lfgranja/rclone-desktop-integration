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
        val probe = File(context.cacheDir, "bridge-probe.txt").apply { writeBytes(payload) }

        // On-the-fly connection string: the local backend takes its root from
        // the fs string after `:local:`, not from a config `root` parameter
        // (a named local remote ignores `parameters.root` and roots at cwd).
        val remote = ":local:${context.cacheDir.absolutePath}"

        val bridge = GomobileStatusBridge(GomobileRpc())
        assertEquals(payload.size.toLong(), bridge.size(remote, "bridge-probe.txt"))
        assertArrayEquals(payload, bridge.read(remote, "bridge-probe.txt", 0, payload.size))
        assertArrayEquals(
            payload.copyOfRange(3, 10),
            bridge.read(remote, "bridge-probe.txt", 3, 7),
        )
        probe.delete()
    }
}
