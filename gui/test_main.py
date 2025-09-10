#!/usr/bin/env python3
# ruff: noqa: E402
"""Test module for the Rclone Settings GUI application.

This module contains unit tests for the functions and classes
in the main GUI application, using stubs to avoid GUI rendering.
"""

# Import necessary standard libraries
import os  # Used for operating system dependent functionality, like path manipulation
import subprocess  # Used to run external commands, like rclone
import sys  # Used to manipulate Python's runtime environment, like sys.path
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


# --- GTK Stubbing ---
# The following classes are stubs for the GTK library (via PyGObject).
# Stubs are placeholder implementations of classes that are used for testing.
# They allow us to test the application logic without needing the actual GTK
# libraries installed or a graphical environment, which is crucial for automated testing.


class _GiStub:
    """A stub for the `gi` module to allow running tests without GTK installed."""

    def require_version(self, *args: str, **kwargs: Any) -> None:
        """Mock for the `gi.require_version` method. Does nothing."""
        pass


class _GtkStub:
    """A stub for the `Gtk` module with minimal implementations of required classes."""

    class Application:
        """Stub for `Gtk.Application`."""

        def __init__(self, *args: Any, **kwargs: Any) -> None:
            """Initializes the stub. Does nothing."""
            pass

        def connect(self, *args: Any, **kwargs: Any) -> None:
            """Mock for the `connect` method. Does nothing."""
            pass

        def run(self, *args: Any, **kwargs: Any) -> int:
            """Mock for the `run` method. Returns 0 to indicate success."""
            return 0

    class ApplicationWindow:
        """Stub for `Gtk.ApplicationWindow`."""

        def __init__(self, application: "_GtkStub.Application", *args: Any, **kwargs: Any) -> None:
            """Initializes the stub with attributes expected by the application code."""
            self.remotes: dict[str, str] = {}  # To store rclone remotes
            self.selected_remote_label: Optional[Any] = None  # To display the selected remote
            self.tree_store: Optional[Any] = None  # The data model for the directory tree
            self.remote_combo: Optional[Any] = None  # The dropdown for selecting remotes
            self.db_path: Optional[str] = None  # The path to the settings database

        def set_title(self, *args: Any, **kwargs: Any) -> None:
            """Mock for `set_title`. Does nothing."""
            pass

        def set_default_size(self, *args: Any, **kwargs: Any) -> None:
            """Mock for `set_default_size`. Does nothing."""
            pass

        def set_child(self, *args: Any, **kwargs: Any) -> None:
            """Mock for `set_child`. Does nothing."""
            pass

        def set_titlebar(self, *args: Any, **kwargs: Any) -> None:
            """Mock for `set_titlebar`. Does nothing."""
            pass

        def present(self, *args: Any, **kwargs: Any) -> None:
            """Mock for `present`. Does nothing."""
            pass

    class Box:
        """Stub for `Gtk.Box` container widget."""

        def __init__(self, orientation: int, spacing: int, *args: Any, **kwargs: Any) -> None:
            """Initializes the stub."""
            self.orientation = orientation
            self.spacing = spacing

        def append(self, *args: Any, **kwargs: Any) -> None:
            """Mock for `append`. Does nothing."""
            pass

    class HeaderBar:
        """Stub for `Gtk.HeaderBar`."""

        def __init__(self, *args: Any, **kwargs: Any) -> None:
            """Initializes the stub. Does nothing."""
            pass

    class Label:
        """Stub for `Gtk.Label` widget."""

        def __init__(self, label: Optional[str] = None, *args: Any, **kwargs: Any) -> None:
            """Initializes the stub."""
            self.label = label

        def set_text(self, text: str) -> None:
            """Sets the text of the label."""
            self.label = text

    class ComboBoxText:
        """Stub for `Gtk.ComboBoxText` widget."""

        def __init__(self, *args: Any, **kwargs: Any) -> None:
            """Initializes the stub."""
            self._placeholder_text: str = ""
            self._active: int = -1
            self._active_text: str = ""
            self._texts: list[str] = []

        def set_placeholder_text(self, text: str) -> None:
            """Sets the placeholder text shown when no item is selected."""
            self._placeholder_text = text

        def append_text(self, text: str) -> None:
            """Appends a new text item to the combo box."""
            self._texts.append(text)

        def get_active(self) -> int:
            """Returns the index of the currently active item."""
            return self._active

        def get_active_text(self) -> Optional[str]:
            """Returns the text of the active item, or None if nothing is selected."""
            if 0 <= self._active < len(self._texts):
                return self._texts[self._active]
            return None

        def connect(self, *args: Any, **kwargs: Any) -> None:
            """Mock for `connect`. Does nothing."""
            pass

    class TreeStore:
        """Stub for `Gtk.TreeStore`, a tree-like data model."""

        def __init__(self, *args: type, **kwargs: Any) -> None:
            """Initializes the stub."""
            self.data: list[list[Any]] = []

        def append(self, parent: Optional[Any], row: list[Any]) -> Any:
            """Appends a new row to the store. Returns a mock iterator (the index)."""
            self.data.append(row)
            return len(self.data) - 1

        def clear(self) -> None:
            """Removes all rows from the store."""
            self.data.clear()

        def get_iter(self, path: Any) -> Any:
            """Returns a mock iterator from a path."""
            return path

        def get_value(self, iter: Any, idx: int) -> Any:
            """Gets a value from the store at a given iterator and column index."""
            if isinstance(iter, int) and 0 <= iter < len(self.data):
                row = self.data[iter]
                if 0 <= idx < len(row):
                    return row[idx]
            return None

        def set_value(self, iter: Any, idx: int, val: Any) -> None:
            """Sets a value in the store at a given iterator and column index."""
            if isinstance(iter, int) and 0 <= iter < len(self.data):
                row = self.data[iter]
                if 0 <= idx < len(row):
                    row[idx] = val

    class TreeView:
        """Stub for `Gtk.TreeView` widget, used to display tree-like data."""

        def __init__(self, model: Optional[Any] = None, *args: Any, **kwargs: Any) -> None:
            """Initializes the stub."""
            self.model = model
            self.columns: list[Any] = []

        def append_column(self, column: Any) -> None:
            """Appends a column to the tree view."""
            self.columns.append(column)

    class CellRendererToggle:
        """Stub for `Gtk.CellRendererToggle` to render a toggle button in a cell."""

        def __init__(self, *args: Any, **kwargs: Any) -> None:
            """Initializes the stub. Does nothing."""
            pass

        def connect(self, *args: Any, **kwargs: Any) -> None:
            """Mock for `connect`. Does nothing."""
            pass

    class CellRendererText:
        """Stub for `Gtk.CellRendererText` to render text in a cell."""

        def __init__(self, *args: Any, **kwargs: Any) -> None:
            """Initializes the stub. Does nothing."""
            pass

    class TreeViewColumn:
        """Stub for `Gtk.TreeViewColumn`."""

        def __init__(
            self, title: Optional[str] = None, renderer: Optional[Any] = None, *args: Any, **kwargs: Any
        ) -> None:
            """Initializes the stub."""
            self.title = title
            self.renderer = renderer

    class ScrolledWindow:
        """Stub for `Gtk.ScrolledWindow` to provide scrollbars."""

        def __init__(self, *args: Any, **kwargs: Any) -> None:
            """Initializes the stub."""
            self.child: Optional[Any] = None
            self.vexpand: bool = False

        def set_child(self, child: Any) -> None:
            """Sets the child widget that will be scrolled."""
            self.child = child

        def set_vexpand(self, expand: bool) -> None:
            """Sets the vertical expand property."""
            self.vexpand = expand

    class Orientation:
        """Stub for `Gtk.Orientation` enum."""

        VERTICAL = 0


# --- Register Stubs ---
# This is the crucial part of the mocking setup.
# We are replacing the actual `gi` and `gi.repository.Gtk` modules in Python's
# module cache (`sys.modules`) with our stub classes.
# This ensures that when the application code (`from gui.main import ...`)
# tries to import GTK, it gets our fake implementations instead of the real ones.
# `MagicMock` is used for `gi.repository` to catch any other attribute access.
sys.modules["gi"] = _GiStub()  # type: ignore
gtk_stub = _GtkStub()
sys.modules["gi.repository"] = MagicMock()
sys.modules["gi.repository.Gtk"] = gtk_stub  # type: ignore

# Now that the GTK modules are mocked, we can safely import the application functions
from gui.main import get_rclone_remotes, get_remote_directory_tree


# --- Test Cases ---
class TestRcloneCommands(unittest.TestCase):
    """Test cases for the rclone command functions (`get_rclone_remotes`, etc.)."""

    # The `@patch` decorator is from `unittest.mock`. It intercepts calls to a specified
    # object (here, `subprocess.run`) and replaces it with a `MagicMock` object.
    # This allows us to control the behavior of external commands during tests.
    @patch("subprocess.run")
    def test_get_rclone_remotes_success(self, mock_run: MagicMock) -> None:
        """Test `get_rclone_remotes` returns parsed JSON on a successful command execution."""
        # --- Arrange ---
        # Create a mock object to represent the result of `subprocess.run`
        mock_result = MagicMock()
        # Set the standard output to a valid JSON string, simulating rclone's output
        mock_result.stdout = '{"remote1": "type1", "remote2": "type2"}'
        # Standard error is empty
        mock_result.stderr = ""
        # The command's return code is 0, indicating success
        mock_result.returncode = 0
        # Configure the `mock_run` patch to return our mock result when called
        mock_run.return_value = mock_result

        # --- Act ---
        # Call the function we are testing
        remotes = get_rclone_remotes()

        # --- Assert ---
        # Check that `subprocess.run` was called exactly once with the expected arguments
        mock_run.assert_called_once_with(["rclone", "config", "dump"], capture_output=True, text=True, check=True)
        # Check that the function correctly parsed the JSON and returned the expected dictionary
        self.assertEqual(remotes, {"remote1": "type1", "remote2": "type2"})

    @patch("subprocess.run")
    def test_get_rclone_remotes_error(self, mock_run: MagicMock) -> None:
        """Test `get_rclone_remotes` handles subprocess errors gracefully."""
        # --- Arrange ---
        # Configure the mock to raise a `CalledProcessError` when `subprocess.run` is called.
        # This simulates the rclone command failing.
        mock_run.side_effect = subprocess.CalledProcessError(1, ["rclone", "config", "dump"])

        # --- Act ---
        # Call the function we are testing
        remotes = get_rclone_remotes()

        # --- Assert ---
        # Check that `subprocess.run` was still called with the correct arguments
        mock_run.assert_called_once_with(["rclone", "config", "dump"], capture_output=True, text=True, check=True)
        # Check that the function returned an empty dictionary as a fallback
        self.assertEqual(remotes, {})

    @patch("subprocess.run")
    def test_get_rclone_remotes_json_error(self, mock_run: MagicMock) -> None:
        """Test `get_rclone_remotes` handles JSON parsing errors gracefully."""
        # --- Arrange ---
        # Create a mock result object
        mock_result = MagicMock()
        # Set the standard output to a string that is NOT valid JSON
        mock_result.stdout = "invalid json"
        mock_result.stderr = ""
        mock_result.returncode = 0
        # Configure the patch to return this mock result
        mock_run.return_value = mock_result

        # --- Act ---
        # Call the function
        remotes = get_rclone_remotes()

        # --- Assert ---
        # Check that `subprocess.run` was called
        mock_run.assert_called_once_with(["rclone", "config", "dump"], capture_output=True, text=True, check=True)
        # Check that the function returned an empty dictionary because it couldn't parse the JSON
        self.assertEqual(remotes, {})

    @patch("subprocess.run")
    def test_get_remote_directory_tree_success(self, mock_run: MagicMock) -> None:
        """Test `get_remote_directory_tree` returns parsed JSON on success."""
        # --- Arrange ---
        # Mock a successful result for the `rclone lsjson` command
        mock_result = MagicMock()
        mock_result.stdout = '[{"Name": "dir1", "Path": "dir1"}, {"Name": "dir2", "Path": "dir2"}]'
        mock_result.stderr = ""
        mock_result.returncode = 0
        mock_run.return_value = mock_result

        # --- Act ---
        # Call the function with a sample remote name
        directory_tree = get_remote_directory_tree("remote1")

        # --- Assert ---
        # Check that the correct `rclone lsjson` command was executed
        mock_run.assert_called_once_with(["rclone", "lsjson", "remote1:"], capture_output=True, text=True, check=True)
        # Check that the function returned the correctly parsed list of directories
        self.assertEqual(directory_tree, [{"Name": "dir1", "Path": "dir1"}, {"Name": "dir2", "Path": "dir2"}])

    @patch("subprocess.run")
    def test_get_remote_directory_tree_error(self, mock_run: MagicMock) -> None:
        """Test `get_remote_directory_tree` handles subprocess errors gracefully."""
        # --- Arrange ---
        # Simulate the `rclone lsjson` command failing
        mock_run.side_effect = subprocess.CalledProcessError(1, ["rclone", "lsjson", "remote1:"])

        # --- Act ---
        # Call the function
        directory_tree = get_remote_directory_tree("remote1")

        # --- Assert ---
        # Check that the command was called as expected
        mock_run.assert_called_once_with(["rclone", "lsjson", "remote1:"], capture_output=True, text=True, check=True)
        # Check that the function returned an empty list as a fallback
        self.assertEqual(directory_tree, [])
