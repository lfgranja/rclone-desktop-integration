"""Test cases for the TTLCache class."""

import asyncio

import pytest

from rclone_rc_client.cache import TTLCache


class TestTTLCache:
    """Tests for the TTLCache class."""

    @pytest.mark.asyncio
    async def test_cache_set_and_get(self) -> None:
        """Test setting and getting values from cache."""
        # Arrange
        cache = TTLCache(ttl_seconds=10)
        key = "test_key"
        value = {"data": "test_value"}

        # Act
        await cache.set(key, value)
        result = await cache.get(key)

        # Assert
        assert result == value

    @pytest.mark.asyncio
    async def test_cache_expiration(self) -> None:
        """Test that cache values expire after TTL."""
        # Arrange
        cache = TTLCache(ttl_seconds=1)  # Short TTL
        key = "test_key"
        value = {"data": "test_value"}

        # Act
        await cache.set(key, value)
        await asyncio.sleep(1.1)  # Wait for expiration (slightly longer than TTL)
        result = await cache.get(key)

        # Assert
        assert result is None

    @pytest.mark.asyncio
    async def test_cache_clear(self) -> None:
        """Test clearing all cache values."""
        # Arrange
        cache = TTLCache(ttl_seconds=10)
        key1 = "test_key1"
        value1 = {"data": "test_value1"}
        key2 = "test_key2"
        value2 = {"data": "test_value2"}

        # Act
        await cache.set(key1, value1)
        await cache.set(key2, value2)
        await cache.clear()
        result1 = await cache.get(key1)
        result2 = await cache.get(key2)

        # Assert
        assert result1 is None
        assert result2 is None

    @pytest.mark.asyncio
    async def test_cache_nonexistent_key(self) -> None:
        """Test getting a non-existent key returns None."""
        # Arrange
        cache = TTLCache(ttl_seconds=10)
        key = "nonexistent_key"

        # Act
        result = await cache.get(key)

        # Assert
        assert result is None
