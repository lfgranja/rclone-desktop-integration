"""An asynchronous, in-memory cache with Time-To-Live (TTL) support.

This module provides a `TTLCache` class that can be used to cache objects
in memory for a specified duration. It is designed to be thread-safe
through the use of `asyncio.Lock`.
"""

import asyncio
import time
from typing import Any, Optional


class TTLCache:
    """A simple, asynchronous, in-memory cache with TTL functionality.

    This cache stores key-value pairs in memory and automatically evicts
    items that have been in the cache for longer than the specified TTL.
    All operations are asynchronous and thread-safe.

    Attributes:
        ttl_seconds (int): The time-to-live for cached items, in seconds.
    """

    def __init__(self, ttl_seconds: int = 60):
        """Initializes the `TTLCache` with a specified TTL.

        Args:
            ttl_seconds: The time-to-live for cached items, in seconds.
        """
        self.ttl_seconds = ttl_seconds
        self._cache: dict[str, dict[str, Any]] = {}
        self._lock = asyncio.Lock()

    async def get(self, key: str) -> Optional[Any]:
        """Retrieves a value from the cache if it exists and has not expired.

        If the item is found but its TTL has expired, it is removed from the
        cache and `None` is returned.

        Args:
            key: The key of the item to retrieve.

        Returns:
            The cached value if it is still valid, otherwise `None`.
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
        """Stores a key-value pair in the cache.

        The item is stored with the current timestamp, which is used to
        determine when its TTL has expired.

        Args:
            key: The key of the item to store.
            value: The value to be cached.
        """
        async with self._lock:
            self._cache[key] = {"value": value, "timestamp": time.time()}

    async def clear(self) -> None:
        """Removes all items from the cache."""
        async with self._lock:
            self._cache.clear()
