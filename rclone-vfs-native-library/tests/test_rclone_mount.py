"""Test cases for the RcloneMount class."""

import requests
from pytest_mock import MockerFixture

from rclone_vfs_native_library.rclone_mount import RcloneMount


def test_rclone_mount_initialization_given_rc_addr_when_init_then_properties_are_set() -> None:
    """Given an rc_addr, when RcloneMount is initialized, then properties are set."""
    # Arrange
    rc_addr = "localhost:5572"

    # Act
    mount = RcloneMount(rc_addr=rc_addr)

    # Assert
    assert mount.rc_url == f"http://{rc_addr}"
    assert isinstance(mount.session, requests.Session)


def test_rclone_mount_initialization_given_rc_user_and_pass_when_init_then_auth_is_set() -> None:
    """Given rc_user and rc_pass, when RcloneMount is initialized, then session auth is set."""
    # Arrange
    rc_addr = "localhost:5572"
    rc_user = "user"
    rc_pass = "pass"

    # Act
    mount = RcloneMount(rc_addr=rc_addr, rc_user=rc_user, rc_pass=rc_pass)

    # Assert
    assert mount.session.auth == (rc_user, rc_pass)


def test_connect_rc_given_successful_post_when_connect_then_returns_true(mocker: MockerFixture) -> None:
    """Given a successful POST to core/version, when connect_rc is called, then it returns True."""
    # Arrange
    mount = RcloneMount(rc_addr="localhost:5572")
    mock_post = mocker.patch.object(mount.session, "post")
    mock_post.return_value.raise_for_status.return_value = None
    mock_post.return_value.json.return_value = {}

    # Act
    result = mount.connect_rc()

    # Assert
    assert result is True
    mock_post.assert_called_once_with("http://localhost:5572/core/version", json={})


def test_connect_rc_given_failed_post_when_connect_then_returns_false(mocker: MockerFixture) -> None:
    """Given a failed POST to core/version, when connect_rc is called, then it returns False."""
    # Arrange
    mount = RcloneMount(rc_addr="localhost:5572")
    mock_post = mocker.patch.object(mount.session, "post")
    mock_post.side_effect = requests.exceptions.RequestException("Connection error")

    # Act
    result = mount.connect_rc()

    # Assert
    assert result is False
    mock_post.assert_called_once_with("http://localhost:5572/core/version", json={})


def test_get_file_status_given_successful_post_when_called_then_returns_file_list(mocker: MockerFixture) -> None:
    """Given a successful POST to vfs/list, when get_file_status is called, then it returns a list of files."""
    # Arrange
    mount = RcloneMount(rc_addr="localhost:5572")
    mock_post = mocker.patch.object(mount.session, "post")
    expected_file_list = [{"Path": "file1.txt", "Size": 100, "MimeType": "text/plain"}]
    mock_post.return_value.raise_for_status.return_value = None
    mock_post.return_value.json.return_value = {"entries": expected_file_list}

    # Act
    result = mount.get_file_status()

    # Assert
    assert result == expected_file_list
    mock_post.assert_called_once_with("http://localhost:5572/vfs/list", json={})


def test_get_file_status_given_failed_post_when_called_then_returns_empty_list(mocker: MockerFixture) -> None:
    """Given a failed POST to vfs/list, when get_file_status is called, then it returns an empty list."""
    # Arrange
    mount = RcloneMount(rc_addr="localhost:5572")
    mock_post = mocker.patch.object(mount.session, "post")
    mock_post.side_effect = requests.exceptions.RequestException("Connection error")

    # Act
    result = mount.get_file_status()

    # Assert
    assert result == []
    mock_post.assert_called_once_with("http://localhost:5572/vfs/list", json={})


def test_get_file_status_given_no_entries_key_when_called_then_returns_empty_list(mocker: MockerFixture) -> None:
    """Given a successful POST but no 'entries' key, when get_file_status is called, then it returns an empty list."""
    # Arrange
    mount = RcloneMount(rc_addr="localhost:5572")
    mock_post = mocker.patch.object(mount.session, "post")
    mock_post.return_value.raise_for_status.return_value = None
    mock_post.return_value.json.return_value = {"other_key": "value"}

    # Act
    result = mount.get_file_status()

    # Assert
    assert result == []
    mock_post.assert_called_once_with("http://localhost:5572/vfs/list", json={})


def test_get_file_status_given_non_list_entries_when_called_then_returns_empty_list(mocker: MockerFixture) -> None:
    """Test get_file_status returns empty list if 'entries' is not a list."""
    # Arrange
    mount = RcloneMount(rc_addr="localhost:5572")
    mock_post = mocker.patch.object(mount.session, "post")
    mock_post.return_value.raise_for_status.return_value = None
    mock_post.return_value.json.return_value = {"entries": "not a list"}

    # Act
    result = mount.get_file_status()

    # Assert
    assert result == []
    mock_post.assert_called_once_with("http://localhost:5572/vfs/list", json={})


def test_download_file_given_successful_post_when_called_then_returns_true(mocker: MockerFixture) -> None:
    """Given a successful POST to vfs/refresh, when download_file is called, then it returns True."""
    # Arrange
    mount = RcloneMount(rc_addr="localhost:5572")
    mock_post = mocker.patch.object(mount.session, "post")
    mock_post.return_value.raise_for_status.return_value = None
    mock_post.return_value.json.return_value = {}
    file_path = "path/to/file.txt"

    # Act
    result = mount.download_file(file_path)

    # Assert
    assert result is True
    mock_post.assert_called_once_with("http://localhost:5572/vfs/refresh", json={"path": file_path, "recursive": True})


def test_download_file_given_failed_post_when_called_then_returns_false(mocker: MockerFixture) -> None:
    """Given a failed POST to vfs/refresh, when download_file is called, then it returns False."""
    # Arrange
    mount = RcloneMount(rc_addr="localhost:5572")
    mock_post = mocker.patch.object(mount.session, "post")
    mock_post.side_effect = requests.exceptions.RequestException("Connection error")
    file_path = "path/to/file.txt"

    # Act
    result = mount.download_file(file_path)

    # Assert
    assert result is False
    mock_post.assert_called_once_with("http://localhost:5572/vfs/refresh", json={"path": file_path, "recursive": True})


def test_free_up_space_given_successful_post_when_called_then_returns_true(mocker: MockerFixture) -> None:
    """Given a successful POST to vfs/forget, when free_up_space is called, then it returns True."""
    # Arrange
    mount = RcloneMount(rc_addr="localhost:5572")
    mock_post = mocker.patch.object(mount.session, "post")
    mock_post.return_value.raise_for_status.return_value = None
    mock_post.return_value.json.return_value = {}
    file_path = "path/to/file.txt"

    # Act
    result = mount.free_up_space(file_path)

    # Assert
    assert result is True
    mock_post.assert_called_once_with("http://localhost:5572/vfs/forget", json={"path": file_path})


def test_free_up_space_given_failed_post_when_called_then_returns_false(mocker: MockerFixture) -> None:
    """Given a failed POST to vfs/forget, when free_up_space is called, then it returns False."""
    # Arrange
    mount = RcloneMount(rc_addr="localhost:5572")
    mock_post = mocker.patch.object(mount.session, "post")
    mock_post.side_effect = requests.exceptions.RequestException("Connection error")
    file_path = "path/to/file.txt"

    # Act
    result = mount.free_up_space(file_path)

    # Assert
    assert result is False
    mock_post.assert_called_once_with("http://localhost:5572/vfs/forget", json={"path": file_path})
