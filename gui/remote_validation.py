"""Module for validating rclone remote names."""

import re
from typing import Optional


def validate_remote_name(remote_name: str) -> Optional[str]:
    """Validate an rclone remote name.

    Args:
        remote_name: The remote name to validate.

    Returns:
        The validated remote name if valid, None otherwise.
    """
    # Check if the remote name is empty
    if not remote_name:
        return None
    
    # Check if the remote name contains only valid characters
    # Rclone remote names can contain letters, numbers, underscores, hyphens, and dots
    # but cannot start with a dot or hyphen
    if not re.match(r'^[a-zA-Z0-9][a-zA-Z0-9_.-]*$', remote_name):
        return None
    
    # Check if the remote name is too long (arbitrary limit of 100 characters)
    if len(remote_name) > 100:
        return None
    
    return remote_name


def sanitize_remote_path(remote_name: str, path: str = "") -> str:
    """Sanitize a remote name and path for safe use in commands.

    Args:
        remote_name: The remote name to sanitize.
        path: The path within the remote (optional).

    Returns:
        A sanitized remote:path string.
    """
    validated_name = validate_remote_name(remote_name)
    if validated_name is None:
        raise ValueError(f"Invalid remote name: {remote_name}")
    
    # Ensure path starts with a forward slash if it's not empty
    if path and not path.startswith("/"):
        path = f"/{path}"
    
    return f"{validated_name}:{path}"