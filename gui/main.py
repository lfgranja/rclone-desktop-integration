#!/usr/bin/env python3
"""Main module for the Rclone Settings GUI application.

This module provides a graphical interface for selecting rclone remotes
and browsing their directory structure.
"""

import gi

gi.require_version("Gtk", "4.0")  # noqa: E402
import json  # noqa: E402
import os  # noqa: E402
import sqlite3  # noqa: E402
import subprocess  # noqa: E402
import sys  # noqa: E402
from typing import Any, cast  # noqa: E402

from gi.repository import Gtk  # noqa: E402


def show_error_dialog(window: Gtk.Window, message: str) -> None:
    """Show an error dialog to the user.

    Args:
        window: The parent window for the dialog.
        message: The error message to display.
    """
    dialog = Gtk.MessageDialog(
        transient_for=window,
        flags=0,
        message_type=Gtk.MessageType.ERROR,
        buttons=Gtk.ButtonsType.OK,
        text=message,
    )
    dialog.run()
    dialog.destroy()


def get_rclone_remotes(window: Gtk.Window = None) -> dict[str, Any]:
    """Call `rclone config dump` to get all configured remotes.

    Args:
        window: Optional window to show error dialogs on.

    Returns:
        dict: A dictionary of remotes and their types.
    """
    try:
        result = subprocess.run(["rclone", "config", "dump"], capture_output=True, text=True, check=True)
        return cast(dict[str, Any], json.loads(result.stdout))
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


def get_remote_directory_tree(remote_name: str, window: Gtk.Window = None) -> list[dict[str, Any]]:
    """Execute `rclone lsjson selected-remote: --dirs-only` to fetch the directory tree.

    Args:
        remote_name (str): The name of the remote to list directories for.
        window: Optional window to show error dialogs on.

    Returns:
        list: A list of dictionaries representing the directory tree.
    """
    try:
        result = subprocess.run(
            ["rclone", "lsjson", f"{remote_name}:", "--dirs-only"], capture_output=True, text=True, check=True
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
    """Main window for the Rclone Settings GUI application."""

    def __init__(self, app: Gtk.Application, get_remotes_func: Any | None = None) -> None:
        """Initialize the RcloneSettingsWindow.

        Args:
            app: The Gtk Application instance.
            get_remotes_func: Function to get rclone remotes. If None, uses get_rclone_remotes.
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
        """Initialize the SQLite database for storing user settings."""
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
        """Callback function when a remote is selected from the dropdown.

        Args:
            combo: The ComboBoxText widget that triggered the event.
        """
        selected_index = combo.get_active()
        if selected_index >= 0:
            remote_name = combo.get_active_text()
            if remote_name and remote_name in self.remotes:
                remote_type = self.remotes[remote_name]
                self.selected_remote_label.set_text(f"Selected remote: {remote_name} (Type: {remote_type})")

                # Clear the tree store
                self.tree_store.clear()

                # Get the directory tree for the selected remote
                directory_tree = get_remote_directory_tree(remote_name, self)

                # Populate the tree store with the directory tree
                for item in directory_tree:
                    self.tree_store.append(None, [False, item["Name"], item["Path"]])
            else:
                self.selected_remote_label.set_text("No remote selected")
        else:
            self.selected_remote_label.set_text("No remote selected")

    def on_checkbox_toggled(self, widget: Gtk.CellRendererToggle, path: str) -> None:
        """Callback function when a checkbox is toggled."""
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
    """Activate the application and show the main window.

    Args:
        app: The Gtk Application instance.
    """
    win = RcloneSettingsWindow(application=app)  # type: ignore
    win.present()


def main() -> None:
    """Main entry point for the application."""
    app = Gtk.Application(application_id="com.example.rclonesettings")
    app.connect("activate", on_activate)
    app.run(sys.argv)


if __name__ == "__main__":
    main()
