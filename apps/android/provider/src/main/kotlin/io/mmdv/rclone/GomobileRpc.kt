package io.mmdv.rclone

import org.mmdv.rclone.gomobile.Gomobile

/**
 * [RcloneRpc] over the in-process librclone binding.
 *
 * The AAR's native library loads on first use; this class is only linked by
 * an application module that packages the AAR. No network listener is opened.
 */
class GomobileRpc : RcloneRpc {
    init {
        Gomobile.rcloneInitialize()
    }

    override fun call(method: String, params: String): RpcResult {
        val result = Gomobile.rcloneRPC(method, params)
        return RpcResult(result.output, result.status.toInt())
    }
}
