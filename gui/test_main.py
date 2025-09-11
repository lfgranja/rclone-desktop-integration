#!/usr/bin/env python3
# ruff: noqa: E402
# mypy: disable-error-code="no-untyped-def,assignment,attr-defined,no-untyped-call"
"""Test module for the Rclone Settings GUI application.

This module contains unit tests for the functions and classes
in the main GUI application, using stubs to avoid GUI rendering.
"""

# Import necessary standard libraries
import os  # Used for operating system dependent functionality, like path manipulation
import sqlite3  # Used to interact with the SQLite database
import subprocess  # Used to run external commands, like rclone
import sys  # Used to manipulate Python's runtime environment, like sys.path
import tempfile  # Used to create temporary files and directories for testing
import unittest  # The standard Python unit testing framework
from typing import Any, Optional  # Used for type hinting
from unittest.mock import MagicMock, patch  # Used for mocking objects during tests

# --- Path Setup ---
# This block adds the parent directory of the current file to the Python path.
# This is necessary because the tests need to import modules from the `gui` directory,
# which is in the parent directory.
# os.path.dirname(__file__) gets the directory of the current script (gui/)
# os.path.join(..., "..") goes one level up to the project root
sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))

# Import the validation functions for testing
from gui.remote_validation import validate_remote_name, sanitize_remote_path


# --- GTK Stubbing ---
# The following classes are stubs for the GTK library (via PyGObject).
# Stubs are placeholder implementations of classes that are used for testing.
# They allow us to test the application logic without needing the actual GTK
# libraries installed or a graphical environment, which is crucial for automated testing.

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

    class ComboBoxText:
        def __init__(self, *args, **kwargs):
            self._active = -1
            self._active_text = None
            self._texts = []

        def set_placeholder_text(self, text):
            pass

        def append_text(self, text):
            self._texts.append(text)

        def connect(self, *args, **kwargs):
            pass

        def get_active(self):
            return self._active

        def get_active_text(self):
            return self._active_text

        def set_active(self, index):
            self._active = index
            if 0 <= index < len(self._texts):
                self._active_text = self._texts[index]

    class Box:
        def __init__(self, *args, **kwargs):
            pass

        def append(self, *args, **kwargs):
            pass

    class HeaderBar:
        def __init__(self, *args, **kwargs):
            pass

    class Label:
        def __init__(self, *args, **kwargs):
            self._text = ""

        def set_text(self, text):
            self._text = text

    class TreeStore:
        def __init__(self, *args, **kwargs):
            self._data = []

        def append(self, parent, row):
            self._data.append(row)
            return len(self._data) - 1

        def clear(self):
            self._data = []

        def get_iter(self, path):
            try:
                index = int(path)
                if 0 <= index < len(self._data):
                    return index
            except (ValueError, TypeError):
                pass
            return None

        def get_value(self, row_iter, column):
            if isinstance(row_iter, int) and 0 <= row_iter < len(self._data):
                row = self._data[row_iter]
                if 0 <= column < len(row):
                    return row[column]
            return None

        def set_value(self, row_iter, column, value):
            if isinstance(row_iter, int) and 0 <= row_iter < len(self._data):
                row = self._data[row_iter]
                if 0 <= column < len(row):
                    row[column] = value

    class TreeView:
        def __init__(self, *args, **kwargs):
            self.model = kwargs.get("model")

        def append_column(self, *args, **kwargs):
            pass

    class TreeViewColumn:
        def __init__(self, *args, **kwargs):
            pass

    class CellRendererToggle:
        def __init__(self, *args, **kwargs):
            pass

        def connect(self, *args, **kwargs):
            pass

    class CellRendererText:
        def __init__(self, *args, **kwargs):
            pass

    class ScrolledWindow:
        def __init__(self, *args, **kwargs):
            pass

        def set_child(self, *args, **kwargs):
            pass

        def set_vexpand(self, *args, **kwargs):
            pass


# Replace the real gi and Gtk modules with our stubs for testing
sys.modules["gi"] = _GiStub()
sys.modules["gi.repository"] = _GtkStub()
sys.modules["gi.repository.Gtk"] = _GtkStub()


# Now we can import from gui.main without needing the real GTK libraries
from gui.main import (
    RcloneSettingsWindow,
    get_rclone_remotes,
    get_remote_directory_tree,
    show_error_dialog,
)


class TestRcloneFunctions(unittest.TestCase):
    """Test cases for the rclone functions."""

    @patch("subprocess.run")
    def test_get_rclone_remotes_success(self, mock_run):
        """Test get_rclone_remotes with successful subprocess execution."""
        # Mock the subprocess result
        mock_result = MagicMock()
        mock_result.stdout = '{"remote1": {"type": "drive"}, "remote2": {"type": "s3"}}'
        mock_result.returncode = 0
        mock_run.return_value = mock_result

        # Call the function
        result = get_rclone_remotes()

        # Verify the result
        self.assertEqual(result, {"remote1": {"type": "drive"}, "remote2": {"type": "s3"}})
        mock_run.assert_called_once_with(["rclone", "config", "dump"], capture_output=True, text=True, check=True)

    @patch("subprocess.run")
    def test_get_rclone_remotes_failure(self, mock_run):
        """Test get_rclone_remotes with subprocess failure."""
        # Mock a subprocess error
        mock_run.side_effect = subprocess.CalledProcessError(1, "rclone config dump")

        # Call the function
        result = get_rclone_remotes()

        # Verify the result
        self.assertEqual(result, {})
        mock_run.assert_called_once_with(["rclone", "config", "dump"], capture_output=True, text=True, check=True)

    @patch("subprocess.run")
    def test_get_remote_directory_tree_success(self, mock_run):
        """Test get_remote_directory_tree with successful subprocess execution."""
        # Mock the subprocess result
        mock_result = MagicMock()
        mock_result.stdout = '[{"Name": "folder1", "Path": "folder1"}, {"Name": "folder2", "Path": "folder2"}]'
        mock_result.returncode = 0
        mock_run.return_value = mock_result

        # Call the function
        result = get_remote_directory_tree("remote1")

        # Verify the result
        expected = [{"Name": "folder1", "Path": "folder1"}, {"Name": "folder2", "Path": "folder2"}]
        self.assertEqual(result, expected)
        mock_run.assert_called_once_with(
            ["rclone", "lsjson", "remote1:", "--dirs-only"], capture_output=True, text=True, check=True
        )

    @patch("subprocess.run")
    def test_get_remote_directory_tree_failure(self, mock_run):
        """Test get_remote_directory_tree with subprocess failure."""
        # Mock a subprocess error
        mock_run.side_effect = subprocess.CalledProcessError(1, "rclone lsjson")

        # Call the function
        result = get_remote_directory_tree("remote1")

        # Verify the result
        self.assertEqual(result, [])
        mock_run.assert_called_once_with(
            ["rclone", "lsjson", "remote1:", "--dirs-only"], capture_output=True, text=True, check=True
        )

    @patch("subprocess.run")
    def test_get_remote_directory_tree_invalid_json(self, mock_run):
        """Test get_remote_directory_tree with invalid JSON response."""
        # Mock the subprocess result with invalid JSON
        mock_result = MagicMock()
        mock_result.stdout = "invalid json"
        mock_result.returncode = 0
        mock_run.return_value = mock_result

        # Call the function
        result = get_remote_directory_tree("remote1")

        # Verify the result
        self.assertEqual(result, [])
        mock_run.assert_called_once_with(
            ["rclone", "lsjson", "remote1:", "--dirs-only"], capture_output=True, text=True, check=True
        )

    def test_show_error_dialog(self):
        """Test show_error_dialog function."""
        # Create a mock window
        mock_window = MagicMock()

        # Call the function (this should not raise an exception)
        show_error_dialog(mock_window, "Test error message")

        # Verify that the window's methods were called
        self.assertTrue(mock_window.run.called)
        self.assertTrue(mock_window.destroy.called)

    @patch("subprocess.run")
    def test_get_rclone_remotes_with_invalid_names(self, mock_run):
        """Test get_rclone_remotes with invalid remote names."""
        # Mock the subprocess result with invalid remote names
        mock_result = MagicMock()
        mock_result.stdout = '{"remote1": {"type": "drive"}, ".invalid": {"type": "s3"}, "valid_remote": {"type": "local"}}'
        mock_result.returncode = 0
        mock_run.return_value = mock_result

        # Call the function
        result = get_rclone_remotes()

        # Verify that only valid remote names are returned
        self.assertEqual(result, {"remote1": {"type": "drive"}, "valid_remote": {"type": "local"}})


class TestRcloneSettingsWindow(unittest.TestCase):
    """Test cases for the RcloneSettingsWindow class."""

    def test_init(self):
        """Test the initialization of RcloneSettingsWindow."""
        # Create an app using our stub
        app = _GtkStub.Application()

        # Create a mock function for getting remotes
        def mock_get_remotes():
            return {"remote1": {"type": "drive"}, "remote2": {"type": "s3"}}

        # Create the window
        window = RcloneSettingsWindow(app, mock_get_remotes)

        # Verify that the window was created with the correct remotes
        self.assertEqual(window.remotes, {"remote1": {"type": "drive"}, "remote2": {"type": "s3"}})

    def test_init_database(self):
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

    @patch("gui.main.get_remote_directory_tree")
    def test_on_remote_selected(self, mock_get_tree):
        """Test the on_remote_selected method."""
        # Create an app using our stub
        app = _GtkStub.Application()

        # Create a mock function for getting remotes
        def mock_get_remotes():
            return {"remote1": {"type": "drive"}, "remote2": {"type": "s3"}}

        # Create the window
        window = RcloneSettingsWindow(app, mock_get_remotes)

        # Manually set the attributes for testing
        window.selected_remote_label = MagicMock()
        window.tree_store = MagicMock()

        # Mock the get_remote_directory_tree function to return test data
        mock_get_tree.return_value = [
            {"Name": "folder1", "Path": "folder1"},
            {"Name": "folder2", "Path": "folder2"},
        ]

        # Create a mock combo box
        combo = _GtkStub.ComboBoxText()
        combo._texts = ["remote1", "remote2"]
        combo.set_active(0)  # Select the first remote

        window.on_remote_selected(combo)

        window.selected_remote_label.set_text.assert_called_once_with("Selected remote: remote1 (Type: drive)")
        window.tree_store.clear.assert_called_once()
        mock_get_tree.assert_called_once_with("remote1", window)

    def test_on_checkbox_toggled(self):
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


class TestRemoteValidation(unittest.TestCase):
    """Test cases for remote validation functions."""

    def test_valid_remote_names(self) -> None:
        """Test that valid remote names are accepted."""
        valid_names = [
            "remote",
            "remote123",
            "remote_name",
            "remote-name",
            "remote.name",
            "Remote.Name123",
        ]
        
        for name in valid_names:
            with self.subTest(name=name):
                self.assertEqual(validate_remote_name(name), name)

    def test_invalid_remote_names(self) -> None:
        """Test that invalid remote names are rejected."""
        invalid_names = [
            "",  # Empty string
            ".remote",  # Starts with dot
            "-remote",  # Starts with hyphen
            "remote$",  # Invalid character
            "remote name",  # Space
        ]
        
        for name in invalid_names:
            with self.subTest(name=name):
                self.assertIsNone(validate_remote_name(name))


if __name__ == "__main__":
    unittest.main()