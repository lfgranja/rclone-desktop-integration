package io.mmdv.rclone

import org.junit.Assert.assertEquals
import org.junit.Test

class ProviderAvailabilityPolicyTest {
    @Test
    fun noProviderWinsOverRemotes() {
        assertEquals(
            ProviderAvailability.NO_PROVIDER,
            ProviderAvailabilityPolicy.evaluate(providerResolvable = false, remotes = listOf("gdrive")),
        )
    }

    @Test
    fun providerWithoutRemotesIsNoRemotes() {
        assertEquals(
            ProviderAvailability.NO_REMOTES,
            ProviderAvailabilityPolicy.evaluate(providerResolvable = true, remotes = emptyList()),
        )
    }

    @Test
    fun providerWithRemotesIsAvailable() {
        assertEquals(
            ProviderAvailability.AVAILABLE,
            ProviderAvailabilityPolicy.evaluate(providerResolvable = true, remotes = listOf("gdrive")),
        )
    }

    @Test
    fun everyStateHasADistinctMessageKey() {
        val keys = ProviderAvailability.entries.map(ProviderAvailabilityPolicy::messageKey)
        assertEquals(ProviderAvailability.entries.size, keys.toSet().size)
    }
}
