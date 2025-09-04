"""Test for the RcloneClient."""

import httpx
import pytest
from pytest_mock import MockerFixture
from rclone_client import RcloneClient


class TestRcloneClient:
    """Tests for the RcloneClient class."""

    @pytest.mark.asyncio
    async def test_get_version_success(self, mocker: MockerFixture) -> None:
        """Test successful retrieval of Rclone version information."""
        # Mock a successful response from the Rclone RC API
        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 200
        mock_response.json.return_value = {
            "version": "v1.67.0",
            "arch": "amd64",
            "os": "linux",
            "goVersion": "go1.22.4",
            "buildDate": "2024-06-10T10:00:00Z",
            "is32Bit": False,
            "isBeta": False,
        }

        client = RcloneClient(base_url="http://localhost:5572")
        # Mock the async client's post method
        mock_post = mocker.patch.object(client.client, "post", return_value=mock_response)

        version_info = await client.get_version()

        # Assert that httpx.AsyncClient.post was called correctly
        mock_post.assert_called_once_with("http://localhost:5572/core/version", json={})

        # Assert the returned version information
        assert version_info["version"] == "v1.67.0"
        assert version_info["os"] == "linux"
        await client.close()

    @pytest.mark.asyncio
    async def test_list_operations_success(self, mocker: MockerFixture) -> None:
        """Test successful listing of operations."""
        # Mock a successful response from the Rclone RC API
        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 200
        mock_response.json.return_value = {
            "list": [
                {"Path": "file1.txt", "Size": 100, "IsDir": False},
                {"Path": "dir1", "Size": -1, "IsDir": True},
            ]
        }

        client = RcloneClient(base_url="http://localhost:5572")
        remote = "myremote"
        path = "mypath"

        # Mock the async client's post method
        mock_post = mocker.patch.object(client.client, "post", return_value=mock_response)

        list_info = await client.list_operations(remote=remote, path=path)

        # Assert that httpx.AsyncClient.post was called correctly
        mock_post.assert_called_once_with("http://localhost:5572/operations/list", json={"fs": remote, "remote": path})

        # Assert the returned list information
        assert len(list_info["list"]) == 2
        assert list_info["list"][0]["Path"] == "file1.txt"
        assert list_info["list"][1]["IsDir"] is True
        await client.close()

    @pytest.mark.asyncio
    async def test_vfs_dir_status_success(self, mocker: MockerFixture) -> None:
        """Test successful retrieval of directory status."""
        # Mock a successful response from the Rclone RC API
        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 200
        mock_response.json.return_value = {
            "Name": "mypath",
            "Size": 1024,
            "ModTime": "2023-01-01T00:00:00Z",
            "IsDir": True,
        }

        client = RcloneClient(base_url="http://localhost:5572")
        remote = "myremote"
        path = "mypath"

        # Mock the async client's post method
        mock_post = mocker.patch.object(client.client, "post", return_value=mock_response)

        status_info = await client.vfs_dir_status(remote=remote, path=path)

        # Assert that httpx.AsyncClient.post was called correctly
        mock_post.assert_called_once_with("http://localhost:5572/vfs/dir-status", json={"fs": remote, "remote": path})

        # Assert the returned status information
        assert status_info["Name"] == "mypath"
        assert status_info["IsDir"] is True
        await client.close()

    @pytest.mark.asyncio
    async def test_vfs_file_status_success(self, mocker: MockerFixture) -> None:
        """Test successful retrieval of file status."""
        # Mock a successful response from the Rclone RC API
        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 200
        mock_response.json.return_value = {
            "Name": "myfile.txt",
            "Size": 1024,
            "ModTime": "2023-01-01T00:00:00Z",
            "IsDir": False,
            "MimeType": "text/plain",
        }

        client = RcloneClient(base_url="http://localhost:5572")
        remote = "myremote"
        path = "myfile.txt"

        # Mock the async client's post method
        mock_post = mocker.patch.object(client.client, "post", return_value=mock_response)

        status_info = await client.vfs_file_status(remote=remote, path=path)

        # Assert that httpx.AsyncClient.post was called correctly
        mock_post.assert_called_once_with("http://localhost:5572/vfs/file-status", json={"fs": remote, "remote": path})

        # Assert the returned status information
        assert status_info["Name"] == "myfile.txt"
        assert status_info["IsDir"] is False
        assert status_info["MimeType"] == "text/plain"
        await client.close()
