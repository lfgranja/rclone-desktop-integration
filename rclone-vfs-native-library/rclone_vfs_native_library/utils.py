"""Utility functions for the rclone VFS native library."""

import re

# Define a regex pattern for invalid characters in rclone remote names
# Based on rclone documentation, common invalid characters include: / \ : * ? " < > | ~
# Also, leading/trailing spaces are invalid, and empty string is invalid.
# Control characters are are also invalid.
INVALID_REMOTE_NAME_CHARS_PATTERN = re.compile(r'[ /\\:*?"<>|~\x00-\x1f]')


def is_valid_remote_name(name: str) -> bool:
    r"""Validates if a given string is a valid rclone remote name.

    According to rclone documentation, remote names cannot contain certain special
    characters (e.g., '/', '\', ':', '*', '?', '"', '<', '>', '|', '~') and cannot be empty or contain
    leading/trailing spaces or control characters.

    Args:
        name: The string to validate as an rclone remote name.

    Returns:
        True if the name is valid, False otherwise.
    """
    if not name:
        return False

    # Check for any invalid characters using the regex pattern
    if INVALID_REMOTE_NAME_CHARS_PATTERN.search(name):
        return False

    return True
