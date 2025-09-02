"""Module for the RcloneMount class."""

from typing import Any, Optional, cast

import requests


class RcloneMount:
    """Represents an rclone mount and provides methods for interaction."""

    def __init__(self, rc_addr: str, rc_user: Optional[str] = None, rc_pass: Optional[str] = None):
        """Initializes an RcloneMount instance.

        Args:
            rc_addr: The address of the rclone remote control (e.g., "localhost:5572").
            rc_user: Optional username for RC authentication.
            rc_pass: Optional password for RC authentication.
        """
        self.session = requests.Session()
        self.rc_url = f"http://{rc_addr}"
        if rc_user and rc_pass:
            self.session.auth = (rc_user, rc_pass)

    def _post(self, operation: str, params: dict[str, Any]) -> dict[str, Any]:
        """Helper method to send POST requests to the rclone remote control API."""
        response = self.session.post(f"{self.rc_url}/{operation}", json=params)
        response.raise_for_status()  # Raise an exception for HTTP errors
        return cast(dict[str, Any], response.json())

    def connect_rc(self) -> bool:
        """Connects to the rclone remote control for this mount.

        Returns:
            True if the connection is successful, False otherwise.
        """
        try:
            self._post("core/version", {})
            return True
        except requests.exceptions.RequestException:
            return False

    def get_file_status(self) -> list[dict[str, Any]]:
        """Gets the list of files and their status from the rclone mount.

        Returns:
            A list of dictionaries, where each dictionary represents a file and its status.
        """
        try:
            output = self._post("vfs/list", {})
            entries = output.get("entries", [])
            if isinstance(entries, list):
                return cast(list[dict[str, Any]], entries)
            return []
        except requests.exceptions.RequestException:
            return []

    def download_file(self, file_path: str) -> bool:
        """Triggers the download of a specific file from the rclone mount.

        Args:
            file_path: The path of the file to download.

        Returns:
            True if the download command was successfully issued, False otherwise.
        """
        try:
            params = {"path": file_path, "recursive": True}
            self._post("vfs/refresh", params)
            return True
        except requests.exceptions.RequestException:
            return False

    def free_up_space(self, file_path: str) -> bool:
        """Triggers the "free up space" action for a specific file on the rclone mount.

        Args:
            file_path: The path of the file to free up space for.

        Returns:
            True if the free up space command was successfully issued, False otherwise.
        """
        try:
            params = {"path": file_path}
            self._post("vfs/forget", params)
            return True
        except requests.exceptions.RequestException:
            return False
