"""A client for interacting with the Rclone Remote Control (RC) API.

This module provides the `RcloneRcClient` class, an asynchronous client for
the Rclone RC API. It supports caching of responses and includes data models
for common API endpoints.
"""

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
    """A base exception for errors related to the Rclone RC API."""

    pass


class RcloneConnectionError(RcloneApiError):
    """Raised when a connection to the Rclone RC API fails."""

    pass


class RcloneCommandError(RcloneApiError):
    """Raised when an Rclone RC command returns an error."""

    pass


class RcloneRcClient:
    """An asynchronous client for the Rclone Remote Control (RC) API.

    This client provides methods for interacting with the Rclone RC API,
    with support for caching responses to improve performance. It should be
    used as an asynchronous context manager to ensure proper handling of
    the underlying HTTP client.

    Attributes:
        base_url (str): The base URL of the Rclone RC API.
        client (httpx.AsyncClient): The HTTP client for making requests.
        cache (TTLCache): A cache for storing API responses.
    """

    def __init__(self, base_url: str = "http://localhost:5572", cache_ttl: int = 60):
        """Initializes the `RcloneRcClient`.

        Args:
            base_url: The base URL for the Rclone RC API.
            cache_ttl: The time-to-live (in seconds) for cached API responses.
        """
        self.base_url = base_url
        self.client = httpx.AsyncClient()
        self.cache = TTLCache(ttl_seconds=cache_ttl)

    async def _post(
        self, command: str, payload: Optional[dict[str, Any]] = None, no_cache: bool = False
    ) -> dict[str, Any]:
        """Sends a POST request to the Rclone RC API.

        This is a general-purpose method for sending commands to the Rclone RC
        API. It handles caching, error handling, and response parsing.

        Args:
            command: The Rclone RC command to execute (e.g., "core/version").
            payload: An optional dictionary to be sent as the JSON payload.
            no_cache: If `True`, the response will not be cached.

        Returns:
            A dictionary containing the JSON response from the API.

        Raises:
            RcloneConnectionError: If a connection to the Rclone RC API cannot
                                   be established.
            RcloneCommandError: If the Rclone RC command returns an error.
            RcloneApiError: For other request-related errors.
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
        """Retrieves the rclone version information.

        This method calls the `core/version` endpoint of the Rclone RC API.

        Returns:
            An `RcloneVersion` object containing the version details.

        Raises:
            RcloneConnectionError: If a connection to the API cannot be made.
            RcloneCommandError: If the API returns an error.
        """
        response = await self._post("core/version")
        return RcloneVersion.from_dict(response)

    async def get_stats(self) -> CoreStats:
        """Retrieves the current transfer statistics from rclone.

        This method calls the `core/stats` endpoint of the Rclone RC API.

        Returns:
            A `CoreStats` object with the current transfer statistics.

        Raises:
            RcloneConnectionError: If a connection to the API cannot be made.
            RcloneCommandError: If the API returns an error.
        """
        response = await self._post("core/stats")
        return CoreStats.from_dict(response)

    async def list_operations(self, remote: str, path: str) -> ListOperationsResponse:
        """Lists files and directories at a given remote path.

        This method calls the `operations/list` endpoint of the Rclone RC API.

        Args:
            remote: The name of the rclone remote.
            path: The path within the remote to list.

        Returns:
            A `ListOperationsResponse` object containing the list of files
            and directories.

        Raises:
            RcloneConnectionError: If a connection to the API cannot be made.
            RcloneCommandError: If the API returns an error.
        """
        payload = {"fs": remote, "remote": path}
        response = await self._post("operations/list", payload)
        return ListOperationsResponse.from_dict(response)

    async def vfs_dir_status(self, remote: str, path: str) -> VfsDirStatus:
        """Gets the status of a directory in the VFS cache.

        This method calls the `vfs/dir-status` endpoint of the Rclone RC API.

        Args:
            remote: The name of the rclone remote.
            path: The path of the directory to get the status for.

        Returns:
            A `VfsDirStatus` object with the directory's status information.

        Raises:
            RcloneConnectionError: If a connection to the API cannot be made.
            RcloneCommandError: If the API returns an error.
        """
        payload = {"fs": remote, "remote": path}
        response = await self._post("vfs/dir-status", payload)
        return VfsDirStatus.from_dict(response)

    async def vfs_file_status(self, remote: str, path: str) -> VfsFileStatus:
        """Gets the status of a file in the VFS cache.

        This method calls the `vfs/file-status` endpoint of the Rclone RC API.

        Args:
            remote: The name of the rclone remote.
            path: The path of the file to get the status for.

        Returns:
            A `VfsFileStatus` object with the file's status information.

        Raises:
            RcloneConnectionError: If a connection to the API cannot be made.
            RcloneCommandError: If the API returns an error.
        """
        payload = {"fs": remote, "remote": path}
        response = await self._post("vfs/file-status", payload)
        return VfsFileStatus.from_dict(response)

    async def vfs_pin(self, remote: str, path: str) -> VfsPinResponse:
        """Pins a file or directory in the VFS cache.

        This method calls the `vfs/pin` endpoint of the Rclone RC API, which
        ensures that a file or directory is kept in the VFS cache until it
        is explicitly unpinned.

        Args:
            remote: The name of the rclone remote.
            path: The path of the file or directory to pin.

        Returns:
            A `VfsPinResponse` object with the result of the operation.

        Raises:
            RcloneConnectionError: If a connection to the API cannot be made.
            RcloneCommandError: If the API returns an error.
        """
        payload = {"fs": remote, "remote": path}
        response = await self._post("vfs/pin", payload, no_cache=True)
    
        # Invalidate cache for the specific path and its parents
        current_path = path
        while current_path:
            await self.cache.delete(f"vfs/file-status:{json.dumps({'fs': remote, 'remote': current_path}, sort_keys=True)}")
            await self.cache.delete(f"vfs/dir-status:{json.dumps({'fs': remote, 'remote': current_path}, sort_keys=True)}")
            if '/' in current_path:
                current_path = current_path.rsplit('/', 1)[0]
            else:
                current_path = ''
    
        return VfsPinResponse.from_dict(response)

    async def vfs_evict(self, remote: str, path: str) -> VfsEvictResponse:
        """Evicts a file or directory from the VFS cache.

        This method calls the `vfs/evict` endpoint of the Rclone RC API, which
        removes a file or directory from the VFS cache to free up space.

        Args:
            remote: The name of the rclone remote.
            path: The path of the file or directory to evict.

        Returns:
            A `VfsEvictResponse` object with the result of the operation.

        Raises:
            RcloneConnectionError: If a connection to the API cannot be made.
            RcloneCommandError: If the API returns an error.
        """
        payload = {"fs": remote, "remote": path}
        response = await self._post("vfs/evict", payload, no_cache=True)
        await self.clear_cache()
        return VfsEvictResponse.from_dict(response)

    async def clear_cache(self) -> None:
        """Clears the API response cache."""
        await self.cache.clear()

    async def close(self) -> None:
        """Closes the underlying HTTP client."""
        await self.client.aclose()

    async def __aenter__(self) -> "RcloneRcClient":
        """Enters the asynchronous context manager.

        Returns:
            The `RcloneRcClient` instance.
        """
        return self

    async def __aexit__(self, exc_type, exc_val, exc_tb) -> None:  # type: ignore[no-untyped-def]
        """Exits the asynchronous context manager and closes the client.

        Args:
            exc_type: The exception type, if any.
            exc_val: The exception value, if any.
            exc_tb: The traceback, if any.
        """
        await self.close()
