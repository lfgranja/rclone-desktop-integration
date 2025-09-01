"""Module for the RcloneMount class."""

import json
from typing import Any, Callable, Union, cast

# Placeholder for the run_shell_command tool. In a real scenario, this would be provided by the agent.
# For testing, we will mock this function.
_run_shell_command_tool: Union[Callable[..., dict[str, Any]], None] = None


def _set_run_shell_command_tool(tool_func: Union[Callable[..., dict[str, Any]], None]) -> None:
    global _run_shell_command_tool
    _run_shell_command_tool = tool_func


class RcloneMount:
    """Represents an rclone mount and provides methods for interaction."""

    def __init__(self, name: str, path: str):
        """Initializes an RcloneMount instance.

        Args:
            name: The name of the rclone remote.
            path: The local path where the rclone remote is mounted.
        """
        self.name = name
        self.path = path

    def connect_rc(self) -> bool:
        """Connects to the rclone remote control for this mount.

        Returns:
            True if the connection is successful, False otherwise.
        """
        # This will call the actual run_shell_command tool (or its mock in tests)
        if _run_shell_command_tool is None:
            raise RuntimeError("run_shell_command tool not set. Cannot connect to rclone RC.")

        result = _run_shell_command_tool(
            command="rclone rc core/version", description="Connect to rclone remote control."
        )
        return bool(result.get("exit_code") == 0)

    def get_file_status(self) -> list[dict[str, Any]]:
        """Gets the list of files and their status from the rclone mount.

        Returns:
            A list of dictionaries, where each dictionary represents a file and its status.
        """
        if _run_shell_command_tool is None:
            raise RuntimeError("run_shell_command tool not set. Cannot get file status.")

        result = _run_shell_command_tool(
            command="rclone rc vfs/list", description="Get list of files and their status."
        )
        if result.get("exit_code") == 0 and result.get("stdout"):
            try:
                output: dict[str, Any] = json.loads(result["stdout"])
                return cast(list[dict[str, Any]], output.get("entries", []))
            except json.JSONDecodeError:
                return []
        return []

    def download_file(self, file_path: str) -> bool:
        """Triggers the download of a specific file from the rclone mount.

        Args:
            file_path: The path of the file to download.

        Returns:
            True if the download command was successfully issued, False otherwise.
        """
        if _run_shell_command_tool is None:
            raise RuntimeError("run_shell_command tool not set. Cannot trigger download.")

        result = _run_shell_command_tool(
            command=f"rclone rc vfs/refresh path='{file_path}' --recursive",
            description=f"Trigger download for {file_path}.",
        )
        return bool(result.get("exit_code") == 0)

    def free_up_space(self, file_path: str) -> bool:
        """Triggers the "free up space" action for a specific file on the rclone mount.

        Args:
            file_path: The path of the file to free up space for.

        Returns:
            True if the free up space command was successfully issued, False otherwise.
        """
        if _run_shell_command_tool is None:
            raise RuntimeError("run_shell_command tool not set. Cannot free up space.")

        result = _run_shell_command_tool(
            command=f"rclone rc vfs/forget path='{file_path}'", description=f"Trigger free up space for {file_path}."
        )
        return bool(result.get("exit_code") == 0)
