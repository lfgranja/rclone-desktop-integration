#!/usr/bin/env python3
"""Main module for the Rclone Settings GUI application.

This module provides a graphical interface for selecting rclone remotes
and browsing their directory structure. It uses GTK4 for the GUI,
and interacts with the rclone command-line tool to fetch information.
User selections are stored in a local SQLite database.
"""

# Import necessary standard libraries
import json  # To parse JSON output from rclone
import os  # To handle file paths, like the database path
import sqlite3  # To manage the local database for settings
import subprocess  # To run the rclone command-line tool
import sys  # For system-specific parameters and functions
import threading  # For async operations
from typing import Any, Callable, Optional, TypedDict, cast  # For type hinting

# Import the GTK library
import gi

# Specify that we want to use GTK version 4.0
gi.require_version("Gtk", "4.0")
from gi.repository import GLib, Gtk  # Import GTK library

# Add the parent directory to the path so we can import from gui
sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))

from gui.remote_validation import sanitize_remote_path, validate_remote_name


# Define a TypedDict for type-safe access to rclone remote data.
# This helps prevent typos and makes the code easier to understand.
class RemoteDict(TypedDict):
    """TypedDict for a remote's configuration details from rclone.

    Attributes:
        type: The type of the remote (e.g., 'drive', 's3').
    """

    type: str


# Define a TypedDict for items listed by `rclone lsjson`.
# This ensures that we access the dictionary keys correctly.
class LsJsonItem(TypedDict):
    """TypedDict for an item returned by `rclone lsjson`.

    Attributes:
        Name: The name of the file or directory.
        Path: The full path of the file or directory within the remote.
    """

    Name: str
    Path: str


def show_error_dialog(window: Gtk.Window, message: str) -> None:
    """Displays an error dialog with a specified message.

    This function creates and shows a GTK error dialog. The dialog is modal
    and must be closed by the user.

    Args:
        window: The parent `Gtk.Window` for the dialog.
        message: The error message to be displayed in the dialog.
    """
    dialog = Gtk.MessageDialog(
        transient_for=window,
        message_type=Gtk.MessageType.ERROR,
        buttons=Gtk.ButtonsType.OK,
        text=message,
    )
    dialog.show()
    dialog.connect("response", lambda dialog, response: dialog.destroy())


def get_rclone_remotes(window: Optional[Gtk.Window] = None) -> dict[str, Any]:
    """Fetches all configured rclone remotes.

    This function executes the `rclone config dump` command to retrieve a list
    of all remotes configured in rclone. It then validates each remote name
    before adding it to the returned dictionary.

    Args:
        window: An optional `Gtk.Window` to parent an error dialog if the
                command fails.

    Returns:
        A dictionary where keys are validated remote names and values are their
        configuration details. Returns an empty dictionary if the command
        fails or no valid remotes are found.
    """
    try:
        result = subprocess.run(["rclone", "config", "dump"], capture_output=True, text=True, check=True)
        remotes = cast(dict[str, Any], json.loads(result.stdout))

        # Validate all remote names
        validated_remotes = {}
        for remote_name, remote_config in remotes.items():
            if validate_remote_name(remote_name) is not None:
                validated_remotes[remote_name] = remote_config
            else:
                print(f"Warning: Skipping invalid remote name: {remote_name}")

        return validated_remotes
    except subprocess.CalledProcessError as e:
        error_msg = f"Error calling rclone config dump: {e}"
        print(error_msg)
        if window:
            show_error_dialog(window, error_msg)
        return {}
    except json.JSONDecodeError as e:
        error_msg = f"Error parsing rclone config dump output: {e}"
        print(error_msg)
        if window:
            show_error_dialog(window, error_msg)
        return {}


def get_remote_directory_tree(remote_name: str, window: Optional[Gtk.Window] = None) -> list[dict[str, Any]]:
    """Fetches the directory tree for a given rclone remote.

    This function executes `rclone lsjson --dirs-only` for the specified remote
    to get a listing of all directories. It validates the remote name before
    executing the command.

    Args:
        remote_name: The name of the rclone remote to list directories for.
        window: An optional `Gtk.Window` to parent an error dialog if the
                command fails.

    Returns:
        A list of dictionaries, where each dictionary represents a directory.
        Returns an empty list if the command fails or there are no directories.
    """
    # Validate the remote name before using it
    validated_name = validate_remote_name(remote_name)
    if validated_name is None:
        error_msg = f"Invalid remote name: {remote_name}"
        print(error_msg)
        if window:
            show_error_dialog(window, error_msg)
        return []

    try:
        # Use the sanitized remote path
        remote_path = sanitize_remote_path(remote_name)
        result = subprocess.run(
            ["rclone", "lsjson", remote_path, "--dirs-only"], capture_output=True, text=True, check=True
        )
        return cast(list[dict[str, Any]], json.loads(result.stdout))
    except subprocess.CalledProcessError as e:
        error_msg = f"Error calling rclone lsjson: {e}"
        print(error_msg)
        if window:
            show_error_dialog(window, error_msg)
        return []
    except json.JSONDecodeError as e:
        error_msg = f"Error parsing rclone lsjson output: {e}"
        print(error_msg)
        if window:
            show_error_dialog(window, error_msg)
        return []


class RcloneSettingsWindow(Gtk.ApplicationWindow):  # type: ignore
    """Main window for the Rclone Settings GUI application.

    This class builds the main application window, including the remote selector,
    directory tree view, and all associated event handlers.

    Attributes:
        db_path (str): The path to the SQLite database file.
        remotes (dict): A dictionary of available rclone remotes.
        remote_combo (Gtk.ComboBoxText): The dropdown for selecting a remote.
        selected_remote_label (Gtk.Label): A label to display the selected remote.
        tree_store (Gtk.TreeStore): The data store for the directory tree view.
        tree_view (Gtk.TreeView): The view for displaying the directory tree.
    """

    def __init__(
        self, app: Gtk.Application, get_remotes_func: Optional[Callable[[], dict[str, RemoteDict]]] = None
    ) -> None:
        """Initializes the RcloneSettingsWindow.

        This method sets up the main window, initializes the database,
        fetches the rclone remotes, and builds the UI.

        Args:
            app: The `Gtk.Application` instance.
            get_remotes_func: An optional function to get rclone remotes. If
                              not provided, `get_rclone_remotes` is used.
        """
        super().__init__(application=app)
        self.set_title("Rclone Settings")
        self.set_default_size(800, 600)

        # Initialize SQLite database
        self.db_path = os.path.join(os.path.expanduser("~"), ".rclone_settings.db")
        self.init_database()

        # Create a main box to hold the widgets
        main_box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        self.set_child(main_box)

        # Create a header bar
        header_bar = Gtk.HeaderBar()
        self.set_titlebar(header_bar)

        # Add a label to the window
        label = Gtk.Label(label="Rclone Remote Selection and Directory Listing")
        main_box.append(label)

        # Get rclone remotes
        if get_remotes_func is None:

            def _get_rclone_remotes() -> dict[str, Any]:
                return get_rclone_remotes(self)

            get_remotes_func = _get_rclone_remotes
        self.remotes = get_remotes_func()

        # Create a dropdown menu for remotes
        self.remote_combo = Gtk.ComboBoxText()
        self.remote_combo.set_placeholder_text("Select a remote")

        # Populate the dropdown with remotes
        if self.remotes:
            for remote_name in self.remotes.keys():
                self.remote_combo.append_text(remote_name)
        else:
            self.remote_combo.append_text("No remotes configured")

        # Connect the dropdown to a callback function
        self.remote_combo.connect("changed", self.on_remote_selected)

        # Add the dropdown to the main box
        main_box.append(self.remote_combo)

        # Create a label to display information about the selected remote
        self.selected_remote_label = Gtk.Label()
        main_box.append(self.selected_remote_label)

        # Create a tree store with an additional column for checkboxes
        self.tree_store = Gtk.TreeStore(bool, str, str)  # Checkbox, Name, Path

        # Create a tree view
        self.tree_view = Gtk.TreeView(model=self.tree_store)

        # Create a toggle renderer for the checkboxes
        toggle_renderer = Gtk.CellRendererToggle()
        toggle_renderer.connect("toggled", self.on_checkbox_toggled)

        # Create columns for the tree view
        checkbox_column = Gtk.TreeViewColumn("Select", toggle_renderer, active=0)
        name_column = Gtk.TreeViewColumn("Name", Gtk.CellRendererText(), text=1)
        path_column = Gtk.TreeViewColumn("Path", Gtk.CellRendererText(), text=2)

        self.tree_view.append_column(checkbox_column)
        self.tree_view.append_column(name_column)
        self.tree_view.append_column(path_column)

        # Add the tree view to a scrollable window
        scrolled_window = Gtk.ScrolledWindow()
        scrolled_window.set_child(self.tree_view)
        scrolled_window.set_vexpand(True)

        # Add the scrollable window to the main box
        main_box.append(scrolled_window)

    def init_database(self) -> None:
        """Initializes the SQLite database for storing user settings.

        This method connects to the SQLite database file specified by
        `self.db_path` and creates the `selected_folders` table if it
        does not already exist. This table is used to persist the user's
        directory selections.
        """
        conn = sqlite3.connect(self.db_path)
        cursor = conn.cursor()

        # Create a table for storing selected folders
        cursor.execute("""
            CREATE TABLE IF NOT EXISTS selected_folders (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                remote_name TEXT NOT NULL,
                folder_path TEXT NOT NULL,
                selected BOOLEAN NOT NULL DEFAULT 0,
                UNIQUE(remote_name, folder_path)
            )
        """)

        conn.commit()
        conn.close()

    def on_remote_selected(self, combo: Gtk.ComboBoxText) -> None:
        """Handles the 'changed' event of the remote selection dropdown.

        This method is called when the user selects a new remote from the
        `remote_combo` dropdown. It updates the UI to reflect the selection
        and initiates an asynchronous fetch of the remote's directory tree.

        Args:
            combo: The `Gtk.ComboBoxText` widget that triggered the event.
        """
        selected_index = combo.get_active()
        if selected_index >= 0:
            remote_name = combo.get_active_text()
            if remote_name and remote_name in self.remotes:
                # Validate the remote name
                validated_name = validate_remote_name(remote_name)
                if validated_name is None:
                    self.selected_remote_label.set_text(f"Invalid remote name: {remote_name}")
                    return

                remote_type = self.remotes[remote_name]
                self.selected_remote_label.set_text(f"Selected remote: {remote_name} (Type: {remote_type})")

                # Clear the tree store
                self.tree_store.clear()

                # Show a loading message while fetching directory tree
                self.tree_store.append(None, [False, "Loading...", ""])

                # Get the directory tree for the selected remote asynchronously
                self._fetch_directory_tree_async(remote_name)
            else:
                self.selected_remote_label.set_text("No remote selected")
        else:
            self.selected_remote_label.set_text("No remote selected")

    def _fetch_directory_tree_async(self, remote_name: str) -> None:
        """Fetches the directory tree asynchronously.

        This method starts a new thread to call `get_remote_directory_tree`
        to avoid blocking the GTK main loop. Once the directory tree is
        fetched, it schedules `_update_tree_view` to be called in the main
        thread to update the UI.

        Args:
            remote_name: The name of the remote for which to fetch the
                         directory tree.
        """

        def fetch_and_update() -> None:
            # Get the directory tree for the selected remote
            directory_tree = get_remote_directory_tree(remote_name, self)

            # Update the UI in the main thread
            GLib.idle_add(self._update_tree_view, directory_tree)

        # Run the fetch operation in a separate thread
        thread = threading.Thread(target=fetch_and_update)
        thread.daemon = True
        thread.start()

    def _update_tree_view(self, directory_tree: list[dict[str, Any]]) -> None:
        """Updates the tree view with the fetched directory tree.

        This method is called from the main GTK thread to safely update the
        `tree_store` with the new directory data. It clears any existing
        data before populating the new tree.

        Args:
            directory_tree: A list of dictionaries representing the directory
                            tree to be displayed.
        """
        # Clear the tree store (removing the loading message)
        self.tree_store.clear()

        # Populate the tree store with the directory tree
        for item in directory_tree:
            self.tree_store.append(None, [False, item["Name"], item["Path"]])

    def on_checkbox_toggled(self, widget: Gtk.CellRendererToggle, path: str) -> None:
        """Handles the 'toggled' event for a checkbox in the tree view.

        This method is called when a user clicks a checkbox in the directory
        tree. It updates the `tree_store` to reflect the new state of the
        checkbox.

        Args:
            widget: The `Gtk.CellRendererToggle` that emitted the signal.
            path: The string representation of the `Gtk.TreePath` to the
                  toggled row.
        """
        # Get the iterator for the row
        row_iter = self.tree_store.get_iter(path)
        if row_iter is None:
            return

        # Get the current value of the checkbox
        current_value = self.tree_store.get_value(row_iter, 0)
        if not isinstance(current_value, bool):
            return

        # Toggle the value
        self.tree_store.set_value(row_iter, 0, not current_value)


def on_activate(app: Gtk.Application) -> None:
    """Activates the application and shows the main window.

    This function is connected to the 'activate' signal of the `Gtk.Application`.
    It creates an instance of `RcloneSettingsWindow` and presents it.

    Args:
        app: The `Gtk.Application` instance.
    """
    win = RcloneSettingsWindow(application=app)  # type: ignore
    win.present()


def main() -> None:
    """The main entry point for the application.

    This function initializes the `Gtk.Application`, connects the 'activate'
    signal, and runs the application.
    """
    app = Gtk.Application(application_id="com.example.rclonesettings")
    app.connect("activate", on_activate)
    app.run(sys.argv)


if __name__ == "__main__":
    main()
