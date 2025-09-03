"""Test cases for the RcloneMount class."""

import httpx
import pytest
from pytest_mock import MockerFixture
from rclone_vfs_native_library.rclone_mount import RcloneConnectionError, RcloneMount


@pytest.mark.asyncio
async def test_rclone_mount_initialization_given_rc_addr_when_init_then_properties_are_set() -> None:
    """Given an rc_addr, when RcloneMount is initialized, then properties are set."""
    # Arrange
    rc_addr = "localhost:5572"

    # Act
    async with RcloneMount(rc_addr=rc_addr) as mount:
        # Assert
        assert mount.rc_url == f"http://{rc_addr}"


@pytest.mark.asyncio
async def test_rclone_mount_initialization_given_rc_user_and_pass_when_init_then_auth_is_set(
    mocker: MockerFixture,
) -> None:
    """Given rc_user and rc_pass, when RcloneMount is initialized, then session auth is set."""
    # Arrange
    rc_addr = "localhost:5572"
    rc_user = "user"
    rc_pass = "pass"

    mock_client_instance = mocker.AsyncMock(spec=httpx.AsyncClient)
    mock_httpx_client_class = mocker.patch("httpx.AsyncClient", return_value=mock_client_instance)
    mock_basic_auth_class = mocker.patch("rclone_vfs_native_library.rclone_mount.BasicAuth", autospec=True)

    # Act
    async with RcloneMount(rc_addr=rc_addr, rc_user=rc_user, rc_pass=rc_pass):
        pass

    # Assert
    mock_basic_auth_class.assert_called_once_with(rc_user, rc_pass)
    mock_httpx_client_class.assert_called_once_with(
        base_url=f"http://{rc_addr}", auth=mock_basic_auth_class.return_value
    )
    mock_client_instance.aclose.assert_awaited_once()


@pytest.mark.asyncio
async def test_connect_rc_given_successful_post_when_connect_then_returns_true(mocker: MockerFixture) -> None:
    """Given a successful POST to core/version, when connect_rc is called, then it returns True."""
    # Arrange
    rc_addr = "localhost:5572"
    async with RcloneMount(rc_addr=rc_addr) as mount:
        mock_response = mocker.AsyncMock(spec=httpx.Response)
        mock_response.raise_for_status.return_value = None
        mock_response.json.return_value = {}
        mock_post = mocker.patch.object(mount._client, "post", return_value=mock_response)

        # Act
        result = await mount.connect_rc()

        # Assert
        assert result is True
        mock_post.assert_called_once_with("/core/version", json={}, timeout=httpx.Timeout(10.0, connect=5.0))


@pytest.mark.asyncio
async def test_connect_rc_given_failed_post_when_connect_then_raises_connection_error(mocker: MockerFixture) -> None:
    """Given a failed POST to core/version, when connect_rc is called, then it raises RcloneConnectionError."""
    # Arrange
    rc_addr = "localhost:5572"
    async with RcloneMount(rc_addr=rc_addr) as mount:
        mock_post = mocker.patch.object(mount._client, "post")
        mock_post.side_effect = httpx.RequestError(
            "Connection error", request=httpx.Request("POST", f"http://{rc_addr}/core/version")
        )

        # Act & Assert
        with pytest.raises(RcloneConnectionError):
            await mount.connect_rc()
        mock_post.assert_called_once_with("/core/version", json={}, timeout=httpx.Timeout(10.0, connect=5.0))


@pytest.mark.asyncio
async def test_get_file_status_given_successful_post_when_called_then_returns_file_list(mocker: MockerFixture) -> None:
    """Given a successful POST to vfs/list, when get_file_status is called, then it returns a list of files."""
    # Arrange
    rc_addr = "localhost:5572"
    async with RcloneMount(rc_addr=rc_addr) as mount:
        mock_response = mocker.AsyncMock(spec=httpx.Response)
        expected_file_list = [{"Path": "file1.txt", "Size": 100, "MimeType": "text/plain"}]
        mock_response.raise_for_status.return_value = None
        mock_response.json.return_value = {"entries": expected_file_list}
        mock_post = mocker.patch.object(mount._client, "post", return_value=mock_response)

        # Act
        result = await mount.get_file_status()

        # Assert
        assert result == expected_file_list
        mock_post.assert_called_once_with("/vfs/list", json={}, timeout=httpx.Timeout(10.0, connect=5.0))


@pytest.mark.asyncio
async def test_get_file_status_given_failed_post_when_called_then_raises_connection_error(
    mocker: MockerFixture,
) -> None:
    """Given a failed POST to vfs/list, when get_file_status is called, then it raises RcloneConnectionError."""
    # Arrange
    rc_addr = "localhost:5572"
    async with RcloneMount(rc_addr=rc_addr) as mount:
        mock_post = mocker.patch.object(mount._client, "post")
        mock_post.side_effect = httpx.RequestError(
            "Connection error", request=httpx.Request("POST", f"http://{rc_addr}/vfs/list")
        )

        # Act & Assert
        with pytest.raises(RcloneConnectionError):
            await mount.get_file_status()
        mock_post.assert_called_once_with("/vfs/list", json={}, timeout=httpx.Timeout(10.0, connect=5.0))


@pytest.mark.asyncio
async def test_get_file_status_given_no_entries_key_when_called_then_returns_empty_list(mocker: MockerFixture) -> None:
    """Given a successful POST but no 'entries' key, when get_file_status is called, then it returns an empty list."""
    # Arrange
    rc_addr = "localhost:5572"
    async with RcloneMount(rc_addr=rc_addr) as mount:
        mock_response = mocker.AsyncMock(spec=httpx.Response)
        mock_response.raise_for_status.return_value = None
        mock_response.json.return_value = {"other_key": "value"}
        mock_post = mocker.patch.object(mount._client, "post", return_value=mock_response)

        # Act
        result = await mount.get_file_status()

        # Assert
        assert result == []
        mock_post.assert_called_once_with("/vfs/list", json={}, timeout=httpx.Timeout(10.0, connect=5.0))


@pytest.mark.asyncio
async def test_get_file_status_given_non_list_entries_when_called_then_returns_empty_list(
    mocker: MockerFixture,
) -> None:
    """Test get_file_status returns empty list if 'entries' is not a list."""
    # Arrange
    rc_addr = "localhost:5572"
    async with RcloneMount(rc_addr=rc_addr) as mount:
        mock_response = mocker.AsyncMock(spec=httpx.Response)
        mock_response.raise_for_status.return_value = None
        mock_response.json.return_value = {"entries": "not a list"}
        mock_post = mocker.patch.object(mount._client, "post", return_value=mock_response)

        # Act
        result = await mount.get_file_status()

        # Assert
        assert result == []
        mock_post.assert_called_once_with("/vfs/list", json={}, timeout=httpx.Timeout(10.0, connect=5.0))


@pytest.mark.asyncio
async def test_download_file_given_successful_post_when_called_then_returns_true(mocker: MockerFixture) -> None:
    """Given a successful POST to vfs/refresh, when download_file is called, then it returns True."""
    # Arrange
    rc_addr = "localhost:5572"
    async with RcloneMount(rc_addr=rc_addr) as mount:
        mock_response = mocker.AsyncMock(spec=httpx.Response)
        mock_response.raise_for_status.return_value = None
        mock_response.json.return_value = {}
        mock_post = mocker.patch.object(mount._client, "post", return_value=mock_response)
        file_path = "path/to/file.txt"

        # Act
        result = await mount.download_file(file_path)

        # Assert
        assert result is True
        mock_post.assert_called_once_with(
            "/vfs/refresh", json={"path": file_path, "recursive": True}, timeout=httpx.Timeout(10.0, connect=5.0)
        )


@pytest.mark.asyncio
async def test_download_file_given_failed_post_when_called_then_raises_connection_error(mocker: MockerFixture) -> None:
    """Given a failed POST to vfs/refresh, when download_file is called, then it raises RcloneConnectionError."""
    # Arrange
    rc_addr = "localhost:5572"
    async with RcloneMount(rc_addr=rc_addr) as mount:
        mock_post = mocker.patch.object(mount._client, "post")
        file_path = "path/to/file.txt"
        mock_post.side_effect = httpx.RequestError(
            "Connection error", request=httpx.Request("POST", f"http://{rc_addr}/vfs/refresh")
        )

        # Act & Assert
        with pytest.raises(RcloneConnectionError):
            await mount.download_file(file_path)
        mock_post.assert_called_once_with(
            "/vfs/refresh", json={"path": file_path, "recursive": True}, timeout=httpx.Timeout(10.0, connect=5.0)
        )


@pytest.mark.asyncio
async def test_free_up_space_given_successful_post_when_called_then_returns_true(mocker: MockerFixture) -> None:
    """Given a successful POST to vfs/forget, when free_up_space is called, then it returns True."""
    # Arrange
    rc_addr = "localhost:5572"
    async with RcloneMount(rc_addr=rc_addr) as mount:
        mock_response = mocker.AsyncMock(spec=httpx.Response)
        mock_response.raise_for_status.return_value = None
        mock_response.json.return_value = {}
        mock_post = mocker.patch.object(mount._client, "post", return_value=mock_response)
        file_path = "path/to/file.txt"

        # Act
        result = await mount.free_up_space(file_path)

        # Assert
        assert result is True
        mock_post.assert_called_once_with(
            "/vfs/forget", json={"path": file_path}, timeout=httpx.Timeout(10.0, connect=5.0)
        )


@pytest.mark.asyncio
async def test_free_up_space_given_failed_post_when_called_then_raises_connection_error(mocker: MockerFixture) -> None:
    """Given a failed POST to vfs/forget, when free_up_space is called, then it raises RcloneConnectionError."""
    # Arrange
    rc_addr = "localhost:5572"
    async with RcloneMount(rc_addr=rc_addr) as mount:
        mock_post = mocker.patch.object(mount._client, "post")
        file_path = "path/to/file.txt"
        mock_post.side_effect = httpx.RequestError(
            "Connection error", request=httpx.Request("POST", f"http://{rc_addr}/vfs/forget")
        )

        # Act & Assert
        with pytest.raises(RcloneConnectionError):
            await mount.free_up_space(file_path)
        mock_post.assert_called_once_with(
            "/vfs/forget", json={"path": file_path}, timeout=httpx.Timeout(10.0, connect=5.0)
        )
