package io.mmdv.rclone

import android.content.Context
import android.content.pm.ProviderInfo
import android.os.ParcelFileDescriptor
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.json.JSONObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import java.util.Base64

/**
 * Write path against the real in-process engine on a device: the provider
 * creates, edits, renames and deletes documents on a memory remote and the
 * engine's own listing/getfile show the result. No fakes for the engine.
 */
@RunWith(AndroidJUnit4::class)
class RcloneDocumentsWriteInstrumentedTest {
    private val remote = "writeprobe"
    private lateinit var rpc: GomobileRpc
    private lateinit var provider: RcloneDocumentsProvider

    @Before
    fun setUp() {
        rpc = GomobileRpc()
        val created = rpc.call(
            "config/create",
            """{"name":"$remote","type":"memory","parameters":{}}""",
        )
        assertEquals(200, created.status)
        val context = ApplicationProvider.getApplicationContext<Context>()
        val write = GomobileWriteBridge(rpc)
        provider = RcloneDocumentsProvider().apply {
            attachInfo(context, ProviderInfo().apply {
                authority = "io.mmdv.rclone.test"
                exported = true
                grantUriPermissions = true
                readPermission = android.Manifest.permission.MANAGE_DOCUMENTS
                writePermission = android.Manifest.permission.MANAGE_DOCUMENTS
            })
            bridge = GomobileStatusBridge(rpc)
            writeBridge = write
            stagedWrite = StagedWrite(File(context.cacheDir, "saf-writes-it"), write)
        }
    }

    @After
    fun tearDown() {
        rpc.call("config/delete", """{"name":"$remote"}""")
    }

    private fun statItem(path: String): String? {
        val result = rpc.call(
            "operations/stat",
            JSONObject().put("fs", "$remote:").put("remote", path).toString(),
        )
        if (result.status != 200) return null
        return JSONObject(result.output).optJSONObject("item")?.optString("Name")
    }

    private fun content(path: String): String {
        val result = rpc.call(
            "operations/getfile",
            JSONObject()
                .put("fs", "$remote:")
                .put("remote", path)
                .put("offset", 0)
                .put("count", 1 shl 20)
                .put("base64", true)
                .toString(),
        )
        assertEquals(200, result.status)
        return String(Base64.getDecoder().decode(JSONObject(result.output).getString("result")))
    }

    private fun await(timeoutMs: Long = 10000, condition: () -> Boolean): Boolean {
        val deadline = System.currentTimeMillis() + timeoutMs
        while (System.currentTimeMillis() < deadline) {
            if (condition()) return true
            Thread.sleep(100)
        }
        return condition()
    }

    @Test
    fun writeThroughTheProviderLandsOnTheRemote() {
        assertEquals(200, rpc.call("operations/mkdir", """{"fs":"$remote:","remote":"dir"}""").status)
        val fd = provider.openDocument(DocumentIds.encode(remote, "dir/a.txt"), "w", null)
        ParcelFileDescriptor.AutoCloseOutputStream(fd).use { it.write("hello device".toByteArray()) }
        assertTrue("upload should land", await { statItem("dir/a.txt") != null })
        assertEquals("hello device", content("dir/a.txt"))
    }

    @Test
    fun emptyClosePreservesTheExistingContent() {
        assertEquals(200, rpc.call("operations/mkdir", """{"fs":"$remote:","remote":"dir"}""").status)
        val context = ApplicationProvider.getApplicationContext<Context>()
        val seed = File(context.cacheDir, "seed.txt").apply { writeText("keep me") }
        val copied = rpc.call(
            "operations/copyfile",
            JSONObject()
                .put("srcFs", seed.parentFile!!.absolutePath)
                .put("srcRemote", seed.name)
                .put("dstFs", "$remote:")
                .put("dstRemote", "dir/keep.txt")
                .toString(),
        )
        assertEquals(200, copied.status)

        provider.openDocument(DocumentIds.encode(remote, "dir/keep.txt"), "w", null).close()

        Thread.sleep(1500)
        assertEquals("keep me", content("dir/keep.txt"))
    }

    @Test
    fun renameAndDeleteThroughTheProvider() {
        assertEquals(200, rpc.call("operations/mkdir", """{"fs":"$remote:","remote":"dir"}""").status)
        val context = ApplicationProvider.getApplicationContext<Context>()
        val seed = File(context.cacheDir, "seed2.txt").apply { writeText("x") }
        assertEquals(
            200,
            rpc.call(
                "operations/copyfile",
                JSONObject()
                    .put("srcFs", seed.parentFile!!.absolutePath)
                    .put("srcRemote", seed.name)
                    .put("dstFs", "$remote:")
                    .put("dstRemote", "dir/old.txt")
                    .toString(),
            ).status,
        )

        val newId = provider.renameDocument(DocumentIds.encode(remote, "dir/old.txt"), "new.txt")
        assertEquals(DocumentIds.encode(remote, "dir/new.txt"), newId)
        assertNull(statItem("dir/old.txt"))
        assertEquals("new.txt", statItem("dir/new.txt"))

        provider.deleteDocument(newId)
        assertNull(statItem("dir/new.txt"))
    }
}
