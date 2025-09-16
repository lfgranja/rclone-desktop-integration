"""Utility functions for the rclone VFS native library.

This module provides helper functions for validating rclone remote names
to ensure they are safe and compliant with rclone's naming conventions.
"""

import re

# A regex pattern for characters that are invalid in rclone remote names.
# Based on rclone documentation, this includes common special characters,
# slashes, control characters, and leading/trailing spaces.
INVALID_REMOTE_NAME_CHARS_PATTERN = re.compile(r'[ /\\:*?"<>|~\x00-\x1f]')


def is_valid_remote_name(name: str) -> bool:
    r"""Validates if a given string is a valid rclone remote name.

    According to rclone documentation, remote names cannot contain certain
    special characters (e.g., '/', '\', ':', '*', '?', '"', '<', '>', '|', '~'),
    be empty, or contain leading/trailing spaces or control characters.

    Args:
        name: The string to be validated as an rclone remote name.

    Returns:
        `True` if the name is a valid rclone remote name, `False` otherwise.
    """
    if not name:
        return False

    # Check for any invalid characters using the regex pattern
    if INVALID_REMOTE_NAME_CHARS_PATTERN.search(name):
        return False

    return True
