"""Module for the RcloneMount class."""

from typing import Any, Optional, cast

import httpx
from httpx import BasicAuth


class RcloneMount:
    """Manages interaction with a specific rclone VFS mount via its Remote Control (RC) API.

    This class provides asynchronous methods to connect to the rclone RC, retrieve file
    and directory status, and trigger actions like downloading or freeing up space.
    It is designed to be used as an asynchronous context manager to ensure proper
    HTTPX client lifecycle management.
    """

    def __init__(self, rc_addr: str, rc_user: Optional[str] = None, rc_pass: Optional[str] = None):
        """Initializes an RcloneMount instance.

        Args:
            rc_addr: The address of the rclone remote control (e.g., "localhost:5572").
            rc_user: Optional username for RC authentication.
            rc_pass: Optional password for RC authentication.
        """
        auth_instance = BasicAuth(rc_user, rc_pass) if rc_user and rc_pass else None
        self._client = httpx.AsyncClient(base_url=f"http://{rc_addr}", auth=auth_instance)
        self.rc_url = f"http://{rc_addr}"

    async def _post(self, operation: str, params: dict[str, Any]) -> dict[str, Any]:
        """Sends an asynchronous POST request to a specified rclone Remote Control API endpoint.

        Args:
            operation: The rclone RC API operation to call (e.g., "core/version", "vfs/list").
            params: A dictionary of parameters to send as JSON in the request body.

        Returns:
            A dictionary containing the JSON response from the rclone RC API.

        Raises:
            httpx.HTTPStatusError: If the response indicates an HTTP error (4xx or 5xx).
            httpx.RequestError: If a network-related error occurs (e.g., connection refused).
        """
        try:
            response = await self._client.post(f"/{operation}", json=params)
            response.raise_for_status()  # Raise an exception for HTTP errors
            return cast(dict[str, Any], response.json())
        except httpx.HTTPStatusError as e:
            # Handle HTTP errors (4xx, 5xx)
            print(f"HTTP error occurred: {e.response.status_code} - {e.response.text}")
            raise  # Re-raise the exception
        except httpx.RequestError as e:
            # Handle network errors (connection refused, timeout, etc.)
            print(f"Network error occurred: {e}")
            raise  # Re-raise the exception

    async def connect_rc(self) -> bool:
        """Connects to the rclone remote control for this mount.

        Returns:
            True if the connection is successful, False otherwise.
        """
        try:
            await self._post("core/version", {})
            return True
        except httpx.RequestError:
            return False

    async def get_file_status(self) -> list[dict[str, Any]]:
        """Gets the list of files and their status from the rclone mount.

        Returns:
            A list of dictionaries, where each dictionary represents a file and its status.
        """
        try:
            output = await self._post("vfs/list", {})
            entries = output.get("entries", [])
            if isinstance(entries, list):
                return cast(list[dict[str, Any]], entries)
            return []
        except httpx.RequestError:
            return []

    async def download_file(self, file_path: str) -> bool:
        """Triggers the download of a specific file from the rclone mount.

        Args:
            file_path: The path of the file to download.

        Returns:
            True if the download command was successfully issued, False otherwise.
        """
        try:
            params = {"path": file_path, "recursive": True}
            await self._post("vfs/refresh", params)
            return True
        except httpx.RequestError:
            return False

    async def free_up_space(self, file_path: str) -> bool:
        """Triggers the "free up space" action for a specific file on the rclone mount.

        Args:
            file_path: The path of the file to free up space for.

        Returns:
            True if the free up space command was successfully issued, False otherwise.
        """
        try:
            params = {"path": file_path}
            await self._post("vfs/forget", params)
            return True
        except httpx.RequestError:
            return False

    async def __aenter__(self) -> "RcloneMount":
        """Enter the asynchronous context manager."""
        return self

    async def __aexit__(self, exc_type: Any, exc_val: Any, exc_tb: Any) -> None:
        """Exit the asynchronous context manager, closing the HTTPX client."""
        await self._client.aclose()
