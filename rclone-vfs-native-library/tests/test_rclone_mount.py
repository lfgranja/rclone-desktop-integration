"""Test cases for the RcloneMount class."""

import pytest
from pytest_mock import MockerFixture

from rclone_vfs_native_library.rclone_mount import RcloneMount, _set_run_shell_command_tool


def test_rclone_mount_initialization_given_name_and_path_when_init_then_properties_are_set() -> None:
    """Given a name and path, when RcloneMount is initialized, then properties are set."""
    # Arrange
    mount_name = "my_remote"
    mount_path = "/path/to/mount"

    # Act
    mount = RcloneMount(mount_name, mount_path)

    # Assert
    assert mount.name == mount_name
    assert mount.path == mount_path


def test_connect_rc_given_valid_mount_when_connect_then_returns_true(mocker: MockerFixture) -> None:
    """Given a valid RcloneMount, when connect_rc is called, then it returns True."""
    # Arrange
    mount = RcloneMount("my_remote", "/path/to/mount")
    mock_run_shell_command = mocker.Mock()
    _set_run_shell_command_tool(mock_run_shell_command)
    mock_run_shell_command.return_value = {"exit_code": 0, "stderr": ""}

    # Act
    result = mount.connect_rc()

    # Assert
    assert result is True
    mock_run_shell_command.assert_called_once_with(
        command="rclone rc core/version", description="Connect to rclone remote control."
    )


def test_connect_rc_given_invalid_mount_when_connect_then_returns_false(mocker: MockerFixture) -> None:
    """Given an invalid RcloneMount, when connect_rc is called, then it returns False."""
    # Arrange
    mount = RcloneMount("my_remote", "/path/to/mount")
    mock_run_shell_command = mocker.Mock()
    _set_run_shell_command_tool(mock_run_shell_command)
    mock_run_shell_command.return_value = {"exit_code": 1, "stderr": "error"}

    # Act
    result = mount.connect_rc()

    # Assert
    assert result is False
    mock_run_shell_command.assert_called_once_with(
        command="rclone rc core/version", description="Connect to rclone remote control."
    )


def test_get_file_status_given_valid_mount_when_called_then_returns_file_list(mocker: MockerFixture) -> None:
    """Given a valid RcloneMount, when get_file_status is called, then it returns a list of files and their status."""
    # Arrange
    mount = RcloneMount("my_remote", "/path/to/mount")
    mock_run_shell_command = mocker.Mock()
    _set_run_shell_command_tool(mock_run_shell_command)
    mock_run_shell_command.return_value = {
        "exit_code": 0,
        "stdout": '{"entries": [{"Path":"file1.txt","Size":100,"MimeType":"text/plain"}]}',
    }
    expected_file_list = [{"Path": "file1.txt", "Size": 100, "MimeType": "text/plain"}]

    # Act
    result = mount.get_file_status()

    # Assert
    assert result == expected_file_list
    mock_run_shell_command.assert_called_once_with(
        command="rclone rc vfs/list", description="Get list of files and their status."
    )


def test_download_file_given_valid_mount_and_file_when_called_then_triggers_download(mocker: MockerFixture) -> None:
    """Given a valid RcloneMount and a file path, when download_file is called, then it triggers the download."""
    # Arrange
    mount = RcloneMount("my_remote", "/path/to/mount")
    mock_run_shell_command = mocker.Mock()
    _set_run_shell_command_tool(mock_run_shell_command)
    file_path = "path/to/file.txt"
    mock_run_shell_command.return_value = {"exit_code": 0}

    # Act
    mount.download_file(file_path)

    # Assert
    mock_run_shell_command.assert_called_once_with(
        command=f"rclone rc vfs/refresh path='{file_path}' --recursive",
        description=f"Trigger download for {file_path}.",
    )


def test_free_up_space_given_valid_mount_and_file_when_called_then_triggers_free_up_space(
    mocker: MockerFixture,
) -> None:
    """Given a valid RcloneMount and a file path, when free_up_space is called, it triggers the action."""
    # Arrange
    mount = RcloneMount("my_remote", "/path/to/mount")
    mock_run_shell_command = mocker.Mock()
    _set_run_shell_command_tool(mock_run_shell_command)
    file_path = "path/to/file.txt"
    mock_run_shell_command.return_value = {"exit_code": 0}

    # Act
    mount.free_up_space(file_path)

    # Assert
    mock_run_shell_command.assert_called_once_with(
        command=f"rclone rc vfs/forget path='{file_path}'", description=f"Trigger free up space for {file_path}."
    )


def test_get_file_status_given_command_fails_when_called_then_returns_empty_list(mocker: MockerFixture) -> None:
    """Given a valid RcloneMount, when get_file_status is called and command fails, it returns an empty list."""
    # Arrange
    mount = RcloneMount("my_remote", "/path/to/mount")
    mock_run_shell_command = mocker.Mock()
    _set_run_shell_command_tool(mock_run_shell_command)
    mock_run_shell_command.return_value = {"exit_code": 1, "stderr": "error"}

    # Act
    result = mount.get_file_status()

    # Assert
    assert result == []
    mock_run_shell_command.assert_called_once_with(
        command="rclone rc vfs/list", description="Get list of files and their status."
    )


def test_get_file_status_given_empty_stdout_when_called_then_returns_empty_list(mocker: MockerFixture) -> None:
    """Given a valid RcloneMount, when get_file_status is called and stdout is empty, then it returns an empty list."""
    # Arrange
    mount = RcloneMount("my_remote", "/path/to/mount")
    mock_run_shell_command = mocker.Mock()
    _set_run_shell_command_tool(mock_run_shell_command)
    mock_run_shell_command.return_value = {"exit_code": 0, "stdout": ""}

    # Act
    result = mount.get_file_status()

    # Assert
    assert result == []
    mock_run_shell_command.assert_called_once_with(
        command="rclone rc vfs/list", description="Get list of files and their status."
    )


def test_get_file_status_given_invalid_json_stdout_when_called_then_returns_empty_list(mocker: MockerFixture) -> None:
    """Given a valid RcloneMount, when get_file_status is called with invalid JSON stdout, it returns an empty list."""
    # Arrange
    mount = RcloneMount("my_remote", "/path/to/mount")
    mock_run_shell_command = mocker.Mock()
    _set_run_shell_command_tool(mock_run_shell_command)
    mock_run_shell_command.return_value = {"exit_code": 0, "stdout": "invalid json"}

    # Act
    result = mount.get_file_status()

    # Assert
    assert result == []
    mock_run_shell_command.assert_called_once_with(
        command="rclone rc vfs/list", description="Get list of files and their status."
    )


def test_connect_rc_given_tool_not_set_when_connect_then_raises_runtime_error() -> None:
    """Given the run_shell_command tool is not set, when connect_rc is called, then it raises a RuntimeError."""
    # Arrange
    _set_run_shell_command_tool(None)  # Ensure the tool is not set
    mount = RcloneMount("my_remote", "/path/to/mount")

    # Act & Assert
    with pytest.raises(RuntimeError) as excinfo:
        mount.connect_rc()
    assert "run_shell_command tool not set. Cannot connect to rclone RC." in str(excinfo.value)


def test_get_file_status_given_tool_not_set_when_called_then_raises_runtime_error() -> None:
    """Given the run_shell_command tool is not set, when get_file_status is called, then it raises a RuntimeError."""
    # Arrange
    _set_run_shell_command_tool(None)
    mount = RcloneMount("my_remote", "/path/to/mount")

    # Act & Assert
    with pytest.raises(RuntimeError) as excinfo:
        mount.get_file_status()
    assert "run_shell_command tool not set. Cannot get file status." in str(excinfo.value)


def test_download_file_given_tool_not_set_when_called_then_raises_runtime_error() -> None:
    """Given the run_shell_command tool is not set, when download_file is called, then it raises a RuntimeError."""
    # Arrange
    _set_run_shell_command_tool(None)
    mount = RcloneMount("my_remote", "/path/to/mount")

    # Act & Assert
    with pytest.raises(RuntimeError) as excinfo:
        mount.download_file("path/to/file.txt")
    assert "run_shell_command tool not set. Cannot trigger download." in str(excinfo.value)


def test_free_up_space_given_tool_not_set_when_called_then_raises_runtime_error() -> None:
    """Given the run_shell_command tool is not set, when free_up_space is called, then it raises a RuntimeError."""
    # Arrange
    _set_run_shell_command_tool(None)
    mount = RcloneMount("my_remote", "/path/to/mount")

    # Act & Assert
    with pytest.raises(RuntimeError) as excinfo:
        mount.free_up_space("path/to/file.txt")
    assert "run_shell_command tool not set. Cannot free up space." in str(excinfo.value)
