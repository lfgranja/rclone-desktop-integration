#!/usr/bin/env python3
# ruff: noqa: E402
# mypy: disable-error-code="no-untyped-def,assignment,attr-defined,no-untyped-call"
"""Test module for the Rclone Settings GUI application.

This module contains unit tests for the functions and classes
in the main GUI application.
"""

import os
import sqlite3
import subprocess
import sys
import tempfile
import types
import unittest
from unittest.mock import MagicMock, patch

# Add the parent directory to the path so we can import from gui
sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))


# Create a more robust stub for the gi module
class _GiStub:
    def require_version(self, *args, **kwargs):
        return None


# Create a stub for the Gtk module with minimal implementations
class _GtkStub:
    class Application:
        def __init__(self, application_id=None, *args, **kwargs):
            self.application_id = application_id

        def connect(self, *args, **kwargs):
            return None

        def run(self, *args, **kwargs):
            return 0

    class Window:
        def __init__(self, *args, **kwargs):
            pass

    class MessageDialog:
        def __init__(self, *args, **kwargs):
            pass

        def run(self):
            return None

        def destroy(self):
            return None

    class MessageType:
        ERROR = 0

    class ButtonsType:
        OK = 0

    class ApplicationWindow:
        def __init__(self, application=None, *args, **kwargs):
            # Initialize attributes that the code expects
            self.remotes = {}
            self.selected_remote_label = None
            self.tree_store = None
            self.remote_combo = None
            self.db_path = None

        def set_title(self, *args, **kwargs):
            pass

        def set_default_size(self, *args, **kwargs):
            pass

        def set_child(self, *args, **kwargs):
            pass

        def set_titlebar(self, *args, **kwargs):
            pass

        def present(self, *args, **kwargs):
            pass

    class Box:
        def __init__(self, orientation=None, spacing=0, *args, **kwargs):
            self.orientation = orientation
            self.spacing = spacing

        def append(self, *args, **kwargs):
            pass

    class HeaderBar:
        def __init__(self, *args, **kwargs):
            pass

    class Label:
        def __init__(self, label=None, *args, **kwargs):
            self.label = label

        def set_text(self, text):
            self.label = text

    class ComboBoxText:
        def __init__(self, *args, **kwargs):
            self._placeholder_text = ""
            self._active = -1
            self._active_text = ""
            self._texts = []

        def set_placeholder_text(self, text):
            self._placeholder_text = text

        def append_text(self, text):
            self._texts.append(text)

        def get_active(self):
            return self._active

        def get_active_text(self):
            if 0 <= self._active < len(self._texts):
                return self._texts[self._active]
            return None

        def connect(self, *args, **kwargs):
            pass

    class TreeStore:
        def __init__(self, *args, **kwargs):
            self.data = []

        def append(self, parent, row):
            self.data.append(row)
            return len(self.data) - 1

        def clear(self):
            self.data = []

        def get_iter(self, path):
            return path

        def get_value(self, iter, idx):
            if isinstance(iter, int) and 0 <= iter < len(self.data):
                row = self.data[iter]
                if 0 <= idx < len(row):
                    return row[idx]
            return None

        def set_value(self, iter, idx, val):
            if isinstance(iter, int) and 0 <= iter < len(self.data):
                row = self.data[iter]
                if 0 <= idx < len(row):
                    row[idx] = val

    class TreeView:
        def __init__(self, model=None, *args, **kwargs):
            self.model = model
            self.columns = []

        def append_column(self, column):
            self.columns.append(column)

    class CellRendererToggle:
        def __init__(self, *args, **kwargs):
            pass

        def connect(self, *args, **kwargs):
            pass

    class CellRendererText:
        def __init__(self, *args, **kwargs):
            pass

    class TreeViewColumn:
        def __init__(self, title=None, renderer=None, *args, **kwargs):
            self.title = title
            self.renderer = renderer

    class ScrolledWindow:
        def __init__(self, *args, **kwargs):
            pass

        def set_child(self, child):
            self.child = child

        def set_vexpand(self, expand):
            self.vexpand = expand

    class Orientation:
        VERTICAL = 0


# Register the stubs in sys.modules
sys.modules["gi"] = _GiStub()
# Create a concrete stub module for gi.repository and Gtk
gi_repository_stub = types.ModuleType("gi.repository")
Gtk_stub = _GtkStub()
gi_repository_stub.Gtk = Gtk_stub
sys.modules["gi.repository"] = gi_repository_stub
sys.modules["gi.repository.Gtk"] = Gtk_stub

from gui.main import RcloneSettingsWindow, get_rclone_remotes, get_remote_directory_tree


class TestRcloneCommands(unittest.TestCase):
    """Test cases for the rclone command functions."""

    @patch("subprocess.run")
    def test_get_rclone_remotes_success(self, mock_run: MagicMock) -> None:
        """Test that rclone config dump command is called correctly and returns parsed JSON."""
        # Mock the subprocess result
        mock_result = MagicMock()
        mock_result.stdout = '{"remote1": "type1", "remote2": "type2"}'
        mock_result.stderr = ""
        mock_result.returncode = 0
        mock_run.return_value = mock_result

        # Call the function
        remotes = get_rclone_remotes()

        # Assertions
        mock_run.assert_called_once_with(["rclone", "config", "dump"], capture_output=True, text=True, check=True)
        self.assertEqual(remotes, {"remote1": "type1", "remote2": "type2"})

    @patch("subprocess.run")
    def test_get_rclone_remotes_error(self, mock_run: MagicMock) -> None:
        """Test that function handles subprocess errors gracefully."""
        # Mock a subprocess error
        mock_run.side_effect = subprocess.CalledProcessError(1, ["rclone", "config", "dump"])

        # Call the function
        remotes = get_rclone_remotes()

        # Assertions
        mock_run.assert_called_once_with(["rclone", "config", "dump"], capture_output=True, text=True, check=True)
        self.assertEqual(remotes, {})

    @patch("subprocess.run")
    def test_get_rclone_remotes_json_error(self, mock_run: MagicMock) -> None:
        """Test that function handles JSON parsing errors gracefully."""
        # Mock the subprocess result with invalid JSON
        mock_result = MagicMock()
        mock_result.stdout = "invalid json"
        mock_result.stderr = ""
        mock_result.returncode = 0  # This should be returncode, not return_value
        mock_run.return_value = mock_result

        # Call the function
        remotes = get_rclone_remotes()

        # Assertions
        mock_run.assert_called_once_with(["rclone", "config", "dump"], capture_output=True, text=True, check=True)
        self.assertEqual(remotes, {})

    @patch("subprocess.run")
    def test_get_remote_directory_tree_success(self, mock_run: MagicMock) -> None:
        """Test that rclone lsjson command is called correctly and returns parsed JSON."""
        # Mock the subprocess result
        mock_result = MagicMock()
        mock_result.stdout = '[{"Name": "dir1", "Path": "dir1"}, {"Name": "dir2", "Path": "dir2"}]'
        mock_result.stderr = ""
        mock_result.returncode = 0
        mock_run.return_value = mock_result

        # Call the function
        directory_tree = get_remote_directory_tree("remote1")

        # Assertions
        mock_run.assert_called_once_with(
            ["rclone", "lsjson", "remote1:", "--dirs-only"], capture_output=True, text=True, check=True
        )
        self.assertEqual(directory_tree, [{"Name": "dir1", "Path": "dir1"}, {"Name": "dir2", "Path": "dir2"}])

    @patch("subprocess.run")
    def test_get_remote_directory_tree_error(self, mock_run: MagicMock) -> None:
        """Test that function handles subprocess errors gracefully."""
        # Mock a subprocess error
        mock_run.side_effect = subprocess.CalledProcessError(1, ["rclone", "lsjson", "remote1:", "--dirs-only"])

        # Call the function
        directory_tree = get_remote_directory_tree("remote1")

        # Assertions
        mock_run.assert_called_once_with(
            ["rclone", "lsjson", "remote1:", "--dirs-only"], capture_output=True, text=True, check=True
        )
        self.assertEqual(directory_tree, [])

    @patch("subprocess.run")
    def test_get_remote_directory_tree_json_error(self, mock_run: MagicMock) -> None:
        """Test that function handles JSON parsing errors gracefully."""
        # Mock the subprocess result with invalid JSON
        mock_result = MagicMock()
        mock_result.stdout = "invalid json"
        mock_result.stderr = ""
        mock_result.returncode = 0  # This should be returncode, not return_value
        mock_run.return_value = mock_result

        # Call the function
        directory_tree = get_remote_directory_tree("remote1")

        # Assertions
        mock_run.assert_called_once_with(
            ["rclone", "lsjson", "remote1:", "--dirs-only"], capture_output=True, text=True, check=True
        )
        self.assertEqual(directory_tree, [])


class TestRcloneSettingsWindow(unittest.TestCase):
    """Test cases for the RcloneSettingsWindow class."""

    def test_init(self) -> None:
        """Test that the window is initialized correctly."""

        # Create a mock function that returns specific values
        def mock_get_remotes():
            return {"remote1": "type1", "remote2": "type2"}

        # Create an app using our stub
        app = _GtkStub.Application()

        # Create the window with our mock function
        window = RcloneSettingsWindow(app, get_remotes_func=mock_get_remotes)

        # Check that the remotes were set correctly
        self.assertEqual(window.remotes, {"remote1": "type1", "remote2": "type2"})

    @patch("gui.main.get_remote_directory_tree")
    def test_on_remote_selected(self, mock_get_tree) -> None:
        """Test the on_remote_selected method."""
        # Configure the mock to return specific values
        mock_get_tree.return_value = [{"Name": "dir1", "Path": "dir1"}]

        # Create an app using our stub
        app = _GtkStub.Application()

        # Create the window - no need to patch __init__ since we're using proper stubs
        window = RcloneSettingsWindow(app)

        # Manually set the attributes for testing
        window.remotes = {"remote1": "type1"}
        window.selected_remote_label = MagicMock()
        window.tree_store = MagicMock()

        combo = MagicMock()
        combo.get_active.return_value = 0
        combo.get_active_text.return_value = "remote1"

        window.on_remote_selected(combo)

        window.selected_remote_label.set_text.assert_called_once_with("Selected remote: remote1 (Type: type1)")
        window.tree_store.clear.assert_called_once()
        mock_get_tree.assert_called_once_with("remote1", window)

    def test_on_checkbox_toggled(self) -> None:
        """Test the on_checkbox_toggled method."""
        # Create an app using our stub
        app = _GtkStub.Application()

        # Create the window - no need to patch __init__ since we're using proper stubs
        window = RcloneSettingsWindow(app)

        # Manually set the attributes for testing
        window.tree_store = MagicMock()
        mock_iter = MagicMock()
        window.tree_store.get_iter.return_value = mock_iter
        window.tree_store.get_value.return_value = False

        window.on_checkbox_toggled(None, "0")

        window.tree_store.get_iter.assert_called_once_with("0")
        window.tree_store.get_value.assert_called_once_with(mock_iter, 0)
        window.tree_store.set_value.assert_called_once_with(mock_iter, 0, True)

    def test_init_database(self) -> None:
        """Test that the database is initialized correctly."""
        # Create an app using our stub
        app = _GtkStub.Application()

        # Create the window - no need to patch __init__ since we're using proper stubs
        window = RcloneSettingsWindow(app)

        with tempfile.NamedTemporaryFile(suffix=".db", delete=False) as tmp_file:
            db_path = tmp_file.name

        # Manually set the db_path attribute for testing
        window.db_path = db_path
        window.init_database()

        # Check if the table exists
        conn = sqlite3.connect(db_path)
        cursor = conn.cursor()
        cursor.execute("SELECT name FROM sqlite_master WHERE type='table' AND name='selected_folders'")
        result = cursor.fetchone()
        conn.close()
        self.assertIsNotNone(result)
        os.unlink(db_path)


if __name__ == "__main__":
    unittest.main()
