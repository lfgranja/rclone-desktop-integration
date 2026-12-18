package io.mmdv.rclone.app

import android.app.Activity
import android.os.Bundle
import android.widget.TextView
import io.mmdv.rclone.GomobileStatusBridge

/**
 * Installable entry for the read-only SAF provider.
 *
 * The provider itself is declared by `:provider` and appears in
 * DocumentsUI; this activity only shows what the in-process engine sees,
 * off the main thread, so a fresh install has a visible, honest state.
 */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val view = TextView(this).apply {
            setPadding(64, 160, 64, 64)
            textSize = 16f
            text = getString(R.string.loading)
        }
        setContentView(view)
        Thread {
            val text = try {
                val remotes = GomobileStatusBridge().remotes()
                if (remotes.isEmpty()) {
                    getString(R.string.no_remotes)
                } else {
                    remotes.joinToString("\n")
                }
            } catch (error: LinkageError) {
                getString(R.string.engine_unavailable, "LinkageError")
            } catch (error: RuntimeException) {
                getString(R.string.engine_unavailable, error.javaClass.simpleName)
            }
            runOnUiThread { view.text = text }
        }.start()
    }
}
