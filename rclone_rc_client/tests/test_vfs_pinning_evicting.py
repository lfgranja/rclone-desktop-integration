"""Test cases for the VFS pinning and evicting functionality."""

import httpx
import pytest
from pytest_mock import MockerFixture

from rclone_rc_client.rclone_rc_client import (
    RcloneCommandError,
    RcloneRcClient,
)


class TestVfsPinningEvicting:
    """Tests for the VFS pinning and evicting functionality."""

    @pytest.mark.asyncio
    async def test_vfs_pin_given_successful_request_when_called_then_returns_success(
        self, mocker: MockerFixture
    ) -> None:
        """Given a successful request, when vfs_pin is called, then it returns success."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)
        remote = "myremote"
        path = "mypath"

        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 200
        mock_response.json.return_value = {"result": "pinned"}

        # Mock the async client's post method
        mock_post = mocker.patch.object(client.client, "post", return_value=mock_response)

        # Act
        result = await client.vfs_pin(remote=remote, path=path)

        # Assert
        assert result == {"result": "pinned"}
        mock_post.assert_called_once_with(f"{base_url}/vfs/pin", json={"fs": remote, "remote": path})
        await client.close()

    @pytest.mark.asyncio
    async def test_vfs_pin_given_failed_request_when_called_then_raises_exception(self, mocker: MockerFixture) -> None:
        """Given a failed request, when vfs_pin is called, then it raises an exception."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)
        remote = "myremote"
        path = "mypath"

        # Create a mock response with error status
        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 400
        mock_response.text = "Bad Request"

        # Mock the async client's post method to raise an HTTPStatusError
        mock_post = mocker.patch.object(client.client, "post")
        request = httpx.Request("POST", f"{base_url}/vfs/pin")
        mock_post.side_effect = httpx.HTTPStatusError("Bad Request", request=request, response=mock_response)

        # Act & Assert
        with pytest.raises(RcloneCommandError):
            await client.vfs_pin(remote=remote, path=path)
        await client.close()

    @pytest.mark.asyncio
    async def test_vfs_evict_given_successful_request_when_called_then_returns_success(
        self, mocker: MockerFixture
    ) -> None:
        """Given a successful request, when vfs_evict is called, then it returns success."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)
        remote = "myremote"
        path = "mypath"

        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 200
        mock_response.json.return_value = {"result": "evicted"}

        # Mock the async client's post method
        mock_post = mocker.patch.object(client.client, "post", return_value=mock_response)

        # Act
        result = await client.vfs_evict(remote=remote, path=path)

        # Assert
        assert result == {"result": "evicted"}
        mock_post.assert_called_once_with(f"{base_url}/vfs/evict", json={"fs": remote, "remote": path})
        await client.close()

    @pytest.mark.asyncio
    async def test_vfs_evict_given_failed_request_when_called_then_raises_exception(
        self, mocker: MockerFixture
    ) -> None:
        """Given a failed request, when vfs_evict is called, then it raises an exception."""
        # Arrange
        base_url = "http://localhost:5572"
        client = RcloneRcClient(base_url=base_url)
        remote = "myremote"
        path = "mypath"

        # Create a mock response with error status
        mock_response = mocker.Mock(spec=httpx.Response)
        mock_response.status_code = 400
        mock_response.text = "Bad Request"

        # Mock the async client's post method to raise an HTTPStatusError
        mock_post = mocker.patch.object(client.client, "post")
        request = httpx.Request("POST", f"{base_url}/vfs/evict")
        mock_post.side_effect = httpx.HTTPStatusError("Bad Request", request=request, response=mock_response)

        # Act & Assert
        with pytest.raises(RcloneCommandError):
            await client.vfs_evict(remote=remote, path=path)
        await client.close()
