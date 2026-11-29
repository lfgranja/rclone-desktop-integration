"""Rclone RC Client for interacting with the Rclone Remote Control (RC) API."""

import json
from typing import Any, Optional

import httpx

from rclone_rc_client.cache import TTLCache
from rclone_rc_client.models import (
    CoreStats,
    ListOperationsResponse,
    RcloneVersion,
    VfsDirStatus,
    VfsEvictResponse,
    VfsFileStatus,
    VfsPinResponse,
)


class RcloneApiError(Exception):
    """Base exception for Rclone API errors."""

    pass


class RcloneConnectionError(RcloneApiError):
    """Exception raised when connection to Rclone RC API fails."""

    pass


class RcloneCommandError(RcloneApiError):
    """Exception raised when an Rclone RC command fails."""

    pass


class RcloneRcClient:
    """A client for interacting with the Rclone Remote Control (RC) API."""

    def __init__(self, base_url: str = "http://localhost:5572", cache_ttl: int = 60):
        """Initialize the RcloneRcClient.

        Args:
            base_url: The base URL of the Rclone RC API. Defaults to "http://localhost:5572".
            cache_ttl: Time-to-live in seconds for cached API responses. Defaults to 60 seconds.

        """
        self.base_url = base_url
        self.client = httpx.AsyncClient()
        self.cache = TTLCache(ttl_seconds=cache_ttl)

    async def _post(
        self, command: str, payload: Optional[dict[str, Any]] = None, no_cache: bool = False
    ) -> dict[str, Any]:
        """Send a POST request to the Rclone RC API.

        Args:
            command: The Rclone RC command (e.g., "core/version").
            payload: The JSON payload for the command.
            no_cache: If True, bypass the cache and don't store the response. Defaults to False.

        Returns:
            The JSON response from the Rclone RC API.

        Raises:
            RcloneConnectionError: If connection to the Rclone RC API fails.
            RcloneCommandError: If the Rclone RC command fails.
            httpx.RequestError: If an HTTP error occurs.

        """
        if payload is None:
            payload = {}

        # Create cache key
        cache_key = f"{command}:{json.dumps(payload, sort_keys=True)}"

        # Try to get from cache first (if caching is enabled)
        if not no_cache:
            cached_response = await self.cache.get(cache_key)
            if cached_response is not None:
                return cached_response  # type: ignore[no-any-return]

        url = f"{self.base_url}/{command}"
        try:
            response = await self.client.post(url, json=payload)
            response.raise_for_status()
            result: dict[str, Any] = response.json()

            # Cache the response (if caching is enabled)
            if not no_cache:
                await self.cache.set(cache_key, result)

            return result
        except httpx.ConnectError as e:
            raise RcloneConnectionError(f"Failed to connect to Rclone RC API at {self.base_url}: {str(e)}") from e
        except httpx.HTTPStatusError as e:
            raise RcloneCommandError(
                f"Rclone RC command '{command}' failed with status {e.response.status_code}: {e.response.text}"
            ) from e
        except httpx.RequestError as e:
            raise RcloneApiError(f"Request to Rclone RC API failed: {str(e)}") from e

    async def get_version(self) -> RcloneVersion:
        """Retrieve the Rclone version information.

        Returns:
            A RcloneVersion object containing Rclone version details.

        Raises:
            RcloneConnectionError: If connection to the Rclone RC API fails.
            RcloneCommandError: If the Rclone RC command fails.

        """
        response = await self._post("core/version")
        return RcloneVersion.from_dict(response)

    async def get_stats(self) -> CoreStats:
        """Retrieve current transfer statistics.

        Returns:
            A CoreStats object containing current transfer statistics.

        Raises:
            RcloneConnectionError: If connection to the Rclone RC API fails.
            RcloneCommandError: If the Rclone RC command fails.

        """
        response = await self._post("core/stats")
        return CoreStats.from_dict(response)

    async def list_operations(self, remote: str, path: str) -> ListOperationsResponse:
        """List files and directories in a given remote path.

        Args:
            remote: The name of the rclone remote.
            path: The path within the remote to list.

        Returns:
            A ListOperationsResponse object containing the list of files and directories.

        Raises:
            RcloneConnectionError: If connection to the Rclone RC API fails.
            RcloneCommandError: If the Rclone RC command fails.

        """
        payload = {"fs": remote, "remote": path}
        response = await self._post("operations/list", payload)
        return ListOperationsResponse.from_dict(response)

    async def vfs_dir_status(self, remote: str, path: str) -> VfsDirStatus:
        """Get the status of a directory in a given remote path.

        Args:
            remote: The name of the rclone remote.
            path: The path within the remote to get status for.

        Returns:
            A VfsDirStatus object containing the directory status information.

        Raises:
            RcloneConnectionError: If connection to the Rclone RC API fails.
            RcloneCommandError: If the Rclone RC command fails.

        """
        payload = {"fs": remote, "remote": path}
        response = await self._post("vfs/dir-status", payload)
        return VfsDirStatus.from_dict(response)

    async def vfs_file_status(self, remote: str, path: str) -> VfsFileStatus:
        """Get the status of a file in a given remote path.

        Args:
            remote: The name of the rclone remote.
            path: The path within the remote to get status for.

        Returns:
            A VfsFileStatus object containing the file status information.

        Raises:
            RcloneConnectionError: If connection to the Rclone RC API fails.
            RcloneCommandError: If the Rclone RC command fails.

        """
        payload = {"fs": remote, "remote": path}
        response = await self._post("vfs/file-status", payload)
        return VfsFileStatus.from_dict(response)

    async def vfs_pin(self, remote: str, path: str) -> VfsPinResponse:
        """Pin a file or directory in the VFS cache.

        Args:
            remote: The name of the rclone remote.
            path: The path within the remote to pin.

        Returns:
            A VfsPinResponse containing the response from the Rclone RC API.

        Raises:
            RcloneConnectionError: If connection to the Rclone RC API fails.
            RcloneCommandError: If the Rclone RC command fails.

        """
        payload = {"fs": remote, "remote": path}
        response = await self._post("vfs/pin", payload, no_cache=True)
        await self.clear_cache()
        return VfsPinResponse.from_dict(response)

    async def vfs_evict(self, remote: str, path: str) -> VfsEvictResponse:
        """Evict a file or directory from the VFS cache.

        Args:
            remote: The name of the rclone remote.
            path: The path within the remote to evict.

        Returns:
            A VfsEvictResponse containing the response from the Rclone RC API.

        Raises:
            RcloneConnectionError: If connection to the Rclone RC API fails.
            RcloneCommandError: If the Rclone RC command fails.

        """
        payload = {"fs": remote, "remote": path}
        response = await self._post("vfs/evict", payload, no_cache=True)
        await self.clear_cache()
        return VfsEvictResponse.from_dict(response)

    async def clear_cache(self) -> None:
        """Clear the API response cache."""
        await self.cache.clear()

    async def close(self) -> None:
        """Close the HTTP client."""
        await self.client.aclose()

    async def __aenter__(self) -> "RcloneRcClient":
        """Enter async context manager."""
        return self

    async def __aexit__(self, exc_type, exc_val, exc_tb) -> None:  # type: ignore[no-untyped-def]
        """Exit async context manager and close the HTTP client."""
        await self.close()
