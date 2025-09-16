"""A module for interacting with an rclone VFS mount via its RC API.

This module provides the `RcloneMount` class, which encapsulates the logic
for sending commands to an rclone mount's Remote Control (RC) interface.
It simplifies tasks such as checking file status, downloading files, and
freeing up space.
"""

from typing import Any, Optional, cast

import httpx
from httpx import BasicAuth


class RcloneMount:
    """Manages interaction with a specific rclone VFS mount via its RC API.

    This class provides asynchronous methods to connect to the rclone RC,
    retrieve file and directory status, and trigger actions like downloading
    or freeing up space. It is designed to be used as an asynchronous context
    manager to ensure proper management of the underlying HTTPX client.

    Attributes:
        rc_url (str): The full URL of the rclone Remote Control interface.
    """

    def __init__(self, rc_addr: str, rc_user: Optional[str] = None, rc_pass: Optional[str] = None):
        """Initializes an `RcloneMount` instance.

        Args:
            rc_addr: The address of the rclone remote control, in the format
                     `"hostname:port"`.
            rc_user: An optional username for RC authentication.
            rc_pass: An optional password for RC authentication.
        """
        auth_instance = BasicAuth(rc_user, rc_pass) if rc_user and rc_pass else None
        self._client = httpx.AsyncClient(base_url=f"http://{rc_addr}", auth=auth_instance)
        self.rc_url = f"http://{rc_addr}"

    async def _post(self, operation: str, params: dict[str, Any]) -> dict[str, Any]:
        """Sends an asynchronous POST request to an rclone RC endpoint.

        This is a helper method for making requests to the rclone RC API.
        It handles sending the JSON payload and raising exceptions for
        unsuccessful responses.

        Args:
            operation: The RC operation to perform (e.g., "core/version").
            params: A dictionary of parameters for the operation.

        Returns:
            A dictionary containing the JSON response from the API.

        Raises:
            httpx.RequestError: If there is an issue with the HTTP request.
        """
        resp = await self._client.post(f"/{operation}", json=params, timeout=httpx.Timeout(10.0, connect=5.0))
        resp.raise_for_status()
        return cast(dict[str, Any], resp.json())

    async def connect_rc(self) -> bool:
        """Checks the connection to the rclone Remote Control.

        This method sends a simple command (`core/version`) to the RC interface
        to verify that a connection can be established and that the interface
        is responsive.

        Returns:
            `True` if the connection is successful, `False` otherwise.
        """
        try:
            await self._post("core/version", {})
            return True
        except httpx.RequestError:
            return False

    async def get_file_status(self) -> list[dict[str, Any]]:
        """Gets the status of all files in the rclone VFS mount.

        This method calls the `vfs/list` RC operation to retrieve a list of
        all files and directories currently in the VFS cache, along with their
        status (e.g., size, modification time).

        Returns:
            A list of dictionaries, where each dictionary represents a file
            or directory and its status. Returns an empty list if the command
            fails.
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
        """Triggers the download of a specific file in the rclone mount.

        This method uses the `vfs/refresh` RC operation to ensure that a
        specific file or directory is fully downloaded and available in the
        VFS cache.

        Args:
            file_path: The path of the file or directory to download.

        Returns:
            `True` if the download command was successfully issued, `False`
            otherwise.
        """
        try:
            params = {"path": file_path, "recursive": True}
            await self._post("vfs/refresh", params)
            return True
        except httpx.RequestError:
            return False

    async def free_up_space(self, file_path: str) -> bool:
        """Frees up space by offloading a file from the VFS cache.

        This method uses the `vfs/forget` RC operation to remove a file or
        directory from the VFS cache, freeing up local disk space. The file
        remains in the remote storage.

        Args:
            file_path: The path of the file or directory to offload.

        Returns:
            `True` if the command was successfully issued, `False` otherwise.
        """
        try:
            params = {"path": file_path}
            await self._post("vfs/forget", params)
            return True
        except httpx.RequestError:
            return False

    async def __aenter__(self) -> "RcloneMount":
        """Enters the asynchronous context manager.

        Returns:
            The `RcloneMount` instance.
        """
        return self

    async def __aexit__(self, exc_type: Any, exc_val: Any, exc_tb: Any) -> None:
        """Exits the asynchronous context manager, closing the HTTPX client.

        This ensures that the underlying `httpx.AsyncClient` is properly
        closed when the context is exited.

        Args:
            exc_type: The exception type, if any.
            exc_val: The exception value, if any.
            exc_tb: The traceback, if any.
        """
        await self._client.aclose()
