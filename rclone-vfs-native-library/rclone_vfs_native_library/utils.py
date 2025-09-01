"""Utility functions for the rclone VFS native library."""

import re

# Define a regex pattern for invalid characters in rclone remote names
# Based on rclone documentation, common invalid characters include: / \ : * ? " < > | ~
# Also, leading/trailing spaces are invalid, and empty string is invalid.
# Control characters are are also invalid.
INVALID_REMOTE_NAME_CHARS_PATTERN = re.compile(r'[ /\\:*?"<>|~\x00-\x1F]')


def is_valid_remote_name(name: str) -> bool:
    """Validate the rclone remote name."""
    if not name:
        return False

    # Check for any invalid characters using the regex pattern
    if INVALID_REMOTE_NAME_CHARS_PATTERN.search(name):
        return False

    return True
