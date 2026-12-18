package io.mmdv.rclone

/**
 * What the Android UI should say about the SAF surface (T036).
 *
 * [ProviderAvailabilityPolicy] is the pure decision; the Android shell
 * resolves `providerResolvable` through `PackageManager` and passes the
 * configured remotes. Whatever the state, there is no native-mount fallback
 * (FR-021).
 */
enum class ProviderAvailability {
    AVAILABLE,
    NO_PROVIDER,
    NO_REMOTES,
}

object ProviderAvailabilityPolicy {
    fun evaluate(providerResolvable: Boolean, remotes: List<String>): ProviderAvailability = when {
        !providerResolvable -> ProviderAvailability.NO_PROVIDER
        remotes.isEmpty() -> ProviderAvailability.NO_REMOTES
        else -> ProviderAvailability.AVAILABLE
    }

    /** Stable key for the UI string resources. */
    fun messageKey(availability: ProviderAvailability): String = when (availability) {
        ProviderAvailability.AVAILABLE -> "android_saf_available"
        ProviderAvailability.NO_PROVIDER -> "android_saf_no_provider"
        ProviderAvailability.NO_REMOTES -> "android_saf_no_remotes"
    }
}
