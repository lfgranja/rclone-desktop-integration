"""Rclone Client for interacting with the Rclone Remote Control (RC) API."""

from typing import Any, Optional

import httpx


class RcloneClient:
    """A client for interacting with the Rclone Remote Control (RC) API."""

    def __init__(self, base_url: str = "http://localhost:5572"):
        """Initialize the RcloneClient.

        Args:
            base_url: The base URL of the Rclone RC API. Defaults to "http://localhost:5572".

        """
        self.base_url = base_url
        self.client = httpx.AsyncClient()

    async def _post(self, command: str, payload: Optional[dict[str, Any]] = None) -> dict[str, Any]:
        """Send a POST request to the Rclone RC API.

        Args:
            command: The Rclone RC command (e.g., "core/version").
            payload: The JSON payload for the command.

        Returns:
            The JSON response from the Rclone RC API.

        Raises:
            httpx.RequestError: If an HTTP error occurs.

        """
        if payload is None:
            payload = {}
        url = f"{self.base_url}/{command}"
        response = await self.client.post(url, json=payload)
        response.raise_for_status()
        return response.json()  # type: ignore[no-any-return]

    async def get_version(self) -> dict[str, Any]:
        """Retrieve the Rclone version information.

        Returns:
            A dictionary containing Rclone version details.

        """
        return await self._post("core/version")

    async def list_operations(self, remote: str, path: str) -> dict[str, Any]:
        """List files and directories in a given remote path.

        Args:
            remote: The name of the rclone remote.
            path: The path within the remote to list.

        Returns:
            A dictionary containing the list of files and directories.

        """
        payload = {"fs": remote, "remote": path}
        return await self._post("operations/list", payload)

    async def vfs_dir_status(self, remote: str, path: str) -> dict[str, Any]:
        """Get the status of a directory in a given remote path.

        Args:
            remote: The name of the rclone remote.
            path: The path within the remote to get status for.

        Returns:
            A dictionary containing the directory status information.

        """
        payload = {"fs": remote, "remote": path}
        return await self._post("vfs/dir-status", payload)

    async def vfs_file_status(self, remote: str, path: str) -> dict[str, Any]:
        """Get the status of a file in a given remote path.

        Args:
            remote: The name of the rclone remote.
            path: The path within the remote to get status for.

        Returns:
            A dictionary containing the file status information.

        """
        payload = {"fs": remote, "remote": path}
        return await self._post("vfs/file-status", payload)

    async def close(self) -> None:
        """Close the HTTP client."""
        await self.client.aclose()
