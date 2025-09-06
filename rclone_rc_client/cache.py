"""Cache implementation with TTL for Rclone RC API responses."""

import asyncio
import time
from typing import Any, Optional


class TTLCache:
    """Simple in-memory cache with time-to-live (TTL) functionality."""

    def __init__(self, ttl_seconds: int = 60):
        """Initialize the cache with a specified TTL.

        Args:
            ttl_seconds: Time-to-live in seconds for cached items. Defaults to 60 seconds.

        """
        self.ttl_seconds = ttl_seconds
        self._cache: dict[str, dict[str, Any]] = {}
        self._lock = asyncio.Lock()

    async def get(self, key: str) -> Optional[Any]:
        """Retrieve a value from the cache if it exists and hasn't expired.

        Args:
            key: The cache key.

        Returns:
            The cached value if it exists and hasn't expired, None otherwise.

        """
        async with self._lock:
            if key in self._cache:
                item = self._cache[key]
                if time.time() - item["timestamp"] < self.ttl_seconds:
                    return item["value"]
                else:
                    # Remove expired item
                    del self._cache[key]
            return None

    async def set(self, key: str, value: Any) -> None:
        """Store a value in the cache with the current timestamp.

        Args:
            key: The cache key.
            value: The value to cache.

        """
        async with self._lock:
            self._cache[key] = {"value": value, "timestamp": time.time()}

    async def clear(self) -> None:
        """Clear all items from the cache."""
        async with self._lock:
            self._cache.clear()
