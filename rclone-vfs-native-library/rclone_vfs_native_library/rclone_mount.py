"""Module for the RcloneMount class."""

import logging
from typing import Any, cast

import httpx
from httpx import BasicAuth


class RcloneMountError(Exception):
    """Base exception for RcloneMount errors."""

    pass


class RcloneConnectionError(RcloneMountError):
    """Raised when there's an issue connecting to the rclone RC."""

    pass


class RcloneRCError(RcloneMountError):
    """Raised when the rclone RC returns an error (e.g., bad request, internal server error)."""

    def __init__(self, message: str, status_code: int | None = None, original_exception: Exception | None = None):
        """Initializes the RcloneRCError.

        Args:
            message: The error message.
            status_code: The HTTP status code of the response, if available.
            original_exception: The original exception that caused this error, if any.
        """
        super().__init__(message)
        self.status_code = status_code
        self.original_exception = original_exception


class RcloneMount:
    """Manages interaction with a specific rclone VFS mount via its Remote Control (RC) API.

    This class provides asynchronous methods to connect to the rclone RC, retrieve file
    and directory status, and trigger actions like downloading or freeing up space.
    It is designed to be used as an asynchronous context manager to ensure proper
    HTTPX client lifecycle management.
    """

    def __init__(self, rc_addr: str, rc_user: str | None = None, rc_pass: str | None = None, use_https: bool = False):
        """Initializes an RcloneMount instance.

        Args:
            rc_addr: The address of the rclone remote control (e.g., "localhost:5572").
            rc_user: Optional username for RC authentication.
            rc_pass: Optional password for RC authentication.
            use_https: Whether to use HTTPS for the connection. Defaults to False.
        """
        protocol = "https" if use_https else "http"
        auth_instance = BasicAuth(rc_user, rc_pass) if rc_user and rc_pass else None
        self._client = httpx.AsyncClient(base_url=f"{protocol}://{rc_addr}", auth=auth_instance)
        self.rc_url = f"{protocol}://{rc_addr}"
        self.logger = logging.getLogger(__name__)

    async def _post(self, operation: str, params: dict[str, Any]) -> dict[str, Any]:
        """Sends an asynchronous POST request to a specified rclone Remote Control API endpoint."""
        resp = await self._client.post(f"/{operation}", json=params, timeout=httpx.Timeout(10.0, connect=5.0))
        resp.raise_for_status()
        return cast(dict[str, Any], resp.json())

    async def connect_rc(self) -> bool:
        """Connects to the rclone remote control for this mount.

        Returns:
            True if the connection is successful, False otherwise.
        """
        try:
            await self._post("core/version", {})
            return True
        except httpx.HTTPStatusError as e:
            self.logger.error("Rclone RC returned an error status: %s - %s", e.response.status_code, e.response.text)
            raise RcloneRCError(f"Rclone RC error: {e.response.status_code}", e.response.status_code, e) from e
        except httpx.RequestError as e:
            self.logger.error("Failed to connect to rclone RC due to network error: %s", e)
            raise RcloneConnectionError(f"Network error connecting to Rclone RC: {e}") from e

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
        except httpx.HTTPStatusError as e:
            self.logger.error(
                "Rclone RC returned an error status for get_file_status: %s - %s",
                e.response.status_code,
                e.response.text,
            )
            raise RcloneRCError(
                f"Rclone RC error for get_file_status: {e.response.status_code}", e.response.status_code, e
            ) from e
        except httpx.RequestError as e:
            self.logger.error("Failed to get file status from rclone RC due to network error: %s", e)
            raise RcloneConnectionError(f"Network error getting file status from Rclone RC: {e}") from e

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
        except httpx.HTTPStatusError as e:
            self.logger.error(
                "Rclone RC returned an error status for download_file %s: %s - %s",
                file_path,
                e.response.status_code,
                e.response.text,
            )
            raise RcloneRCError(
                f"Rclone RC error for download_file {file_path}: {e.response.status_code}", e.response.status_code, e
            ) from e
        except httpx.RequestError as e:
            self.logger.error(
                "Failed to issue download command to rclone RC for file %s due to network error: %s", file_path, e
            )
            raise RcloneConnectionError(f"Network error issuing download command for file {file_path}: {e}") from e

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
        except httpx.HTTPStatusError as e:
            self.logger.error(
                "Rclone RC returned an error status for free_up_space %s: %s - %s",
                file_path,
                e.response.status_code,
                e.response.text,
            )
            raise RcloneRCError(
                f"Rclone RC error for free_up_space {file_path}: {e.response.status_code}", e.response.status_code, e
            ) from e
        except httpx.RequestError as e:
            self.logger.error(
                "Failed to issue free up space command to rclone RC for file %s due to network error: %s", file_path, e
            )
            raise RcloneConnectionError(f"Network error issuing free up space command for file {file_path}: {e}") from e

    async def __aenter__(self) -> "RcloneMount":
        """Enter the asynchronous context manager."""
        return self

    async def __aexit__(self, exc_type: Any, exc_val: Any, exc_tb: Any) -> None:
        """Exit the asynchronous context manager, closing the HTTPX client."""
        await self._client.aclose()
