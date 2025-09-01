"""Test cases for the utility functions."""

import pytest

from rclone_vfs_native_library.utils import is_valid_remote_name


def test_is_valid_remote_name_given_valid_name_when_validate_then_returns_true() -> None:
    """Given a valid remote name, when validate, then returns True."""
    # Arrange
    valid_name = "my_valid_remote"

    # Act
    result = is_valid_remote_name(valid_name)

    # Assert
    assert result is True


def test_is_valid_remote_name_given_invalid_name_when_validate_then_returns_false() -> None:
    """Given an invalid remote name, when validate, then returns False."""
    # Arrange
    invalid_name = "my invalid remote"

    # Act
    result = is_valid_remote_name(invalid_name)

    # Assert
    assert result is False


def test_is_valid_remote_name_given_empty_string_when_validate_then_returns_false() -> None:
    """Given an empty string, when validate, then returns False."""
    # Arrange
    empty_name = ""

    # Act
    result = is_valid_remote_name(empty_name)

    # Assert
    assert result is False


def test_is_valid_remote_name_given_name_with_slash_when_validate_then_returns_false() -> None:
    """Given a remote name with a slash, when validate, then returns False."""
    # Arrange
    name_with_slash = "my/remote"

    # Act
    result = is_valid_remote_name(name_with_slash)

    # Assert
    assert result is False


def test_is_valid_remote_name_given_name_with_backslash_when_validate_then_returns_false() -> None:
    """Given a remote name with a backslash, when validate, then returns False."""
    # Arrange
    name_with_backslash = "my\\remote"

    # Act
    result = is_valid_remote_name(name_with_backslash)

    # Assert
    assert result is False


def test_is_valid_remote_name_given_name_with_leading_trailing_spaces_when_validate_then_returns_false() -> None:
    """Given a remote name with leading/trailing spaces, when validate, then returns False."""
    # Arrange
    name_with_spaces = " my_remote "

    # Act
    result = is_valid_remote_name(name_with_spaces)

    # Assert
    assert result is False


@pytest.mark.parametrize(  # type: ignore
    "invalid_char",
    ["~", "*", "?", ":", "<", ">", '"', "|"],
)
def test_is_valid_remote_name_given_name_with_invalid_char_when_validate_then_returns_false(  # type: ignore
    invalid_char: str,
) -> None:
    """Given a remote name with an invalid character, when validate, then returns False."""
    # Arrange
    invalid_name = f"my_remote_{invalid_char}_test"

    # Act
    result = is_valid_remote_name(invalid_name)

    # Assert
    assert result is False
