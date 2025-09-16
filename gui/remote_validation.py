"""A module for validating and sanitizing rclone remote names and paths.

This module provides functions to ensure that rclone remote names and paths
are valid and safe to use in shell commands, helping to prevent command
injection vulnerabilities and other errors.
"""

import re
from typing import Optional


def validate_remote_name(remote_name: str) -> Optional[str]:
    """Validates an rclone remote name against a set of rules.

    The validation rules are based on typical filesystem and rclone
    constraints. A valid remote name cannot be empty, must not contain
    special characters, and must not exceed a certain length.

    Args:
        remote_name: The rclone remote name to validate.

    Returns:
        The `remote_name` if it is valid, otherwise `None`.
    """
    # Check if the remote name is empty
    if not remote_name:
        return None

    # Check if the remote name contains only valid characters
    # Rclone remote names can contain letters, numbers, underscores, hyphens, and dots
    # but cannot start with a dot or hyphen
    if not re.match(r"^[a-zA-Z0-9][a-zA-Z0-9_.-]*$", remote_name):
        return None

    # Check if the remote name is too long (arbitrary limit of 100 characters)
    if len(remote_name) > 100:
        return None

    return remote_name


def sanitize_remote_path(remote_name: str, path: str = "") -> str:
    """Constructs a sanitized remote path for use in rclone commands.

    This function first validates the `remote_name` using `validate_remote_name`.
    If the name is valid, it constructs a remote path string in the format
    `remote:path`. It also ensures that the path component starts with a
    forward slash if it's not empty.

    Args:
        remote_name: The rclone remote name.
        path: An optional path within the remote.

    Returns:
        A sanitized string in the format `remote:path`.

    Raises:
        ValueError: If the `remote_name` is invalid.
    """
    validated_name = validate_remote_name(remote_name)
    if validated_name is None:
        raise ValueError(f"Invalid remote name: {remote_name}")

    # Ensure path starts with a forward slash if it's not empty
    if path and not path.startswith("/"):
        path = f"/{path}"

    return f"{validated_name}:{path}"
