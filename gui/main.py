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
from typing import Callable, Optional, TypedDict, cast  # For type hinting

# Import the GTK library
import gi
from gi.repository import Gtk

# Specify that we want to use GTK version 4.0
gi.require_version("Gtk", "4.0")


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


def get_rclone_remotes() -> dict[str, RemoteDict]:
    """Call `rclone config dump` to get all configured remotes.

    Returns:
        A dictionary of remotes, where keys are remote names and values
        are their configuration details. Returns an empty dictionary on error.
    """
    try:
        # Run the `rclone config dump` command as a subprocess.
        # `capture_output=True`: Captures stdout and stderr.
        # `text=True`: Decodes stdout/stderr as text.
        # `check=True`: Raises CalledProcessError if the command returns a non-zero exit code.
        result = subprocess.run(["rclone", "config", "dump"], capture_output=True, text=True, check=True)
        # Parse the JSON output from rclone and cast it to our TypedDict for type safety.
        return cast(dict[str, RemoteDict], json.loads(result.stdout))
    except subprocess.CalledProcessError as e:
        # This block runs if the rclone command fails (e.g., rclone not installed).
        print(f"Error calling rclone config dump: {e}")
        return {}
    except json.JSONDecodeError as e:
        # This block runs if the output of the command is not valid JSON.
        print(f"Error parsing rclone config dump output: {e}")
        return {}


def get_remote_directory_tree(remote_name: str) -> list[LsJsonItem]:
    """Execute `rclone lsjson` to fetch the directory tree for a remote.

    Args:
        remote_name: The name of the remote to list directories for.

    Returns:
        A list of dictionaries, each representing a file or directory.
        Returns an empty list on error.
    """
    try:
        # Run the `rclone lsjson` command for the specified remote.
        # The arguments are similar to the `get_rclone_remotes` method.
        result = subprocess.run(
            ["rclone", "lsjson", f"{remote_name}:"],
            capture_output=True,
            text=True,
            check=True,
        )
        # Parse the JSON output and cast it to a list of our LsJsonItem TypedDict.
        return cast(list[LsJsonItem], json.loads(result.stdout))
    except subprocess.CalledProcessError as e:
        # Handle errors if the rclone command fails.
        print(f"Error calling rclone lsjson: {e}")
        return []
    except json.JSONDecodeError as e:
        # Handle errors if the output is not valid JSON.
        print(f"Error parsing rclone lsjson output: {e}")
        return []


# The main class for our application window, inheriting from Gtk.ApplicationWindow.
class RcloneSettingsWindow(Gtk.ApplicationWindow):
    """Main window for the Rclone Settings GUI application.

    This class sets up the main application window, including the remote selector,
    the directory tree view, and the database for storing user preferences.
    """

    # The __init__ method is the constructor for the class.
    def __init__(
        self,
        app: Gtk.Application,  # The application instance
        # Allow injecting a function for getting remotes, which is great for testing
        get_remotes_func: Optional[Callable[[], dict[str, RemoteDict]]] = None,
    ) -> None:
        """Initialize the RcloneSettingsWindow.

        This constructor builds the UI by creating and arranging all the necessary
        GTK widgets, such as the remote dropdown, directory tree view, and labels.
        It also initializes the database connection.

        Args:
            app: The Gtk Application instance.
            get_remotes_func: A function to get rclone remotes. If None,
                              the default `get_rclone_remotes` function is used.
                              This is useful for testing.
        """
        # Call the parent class constructor
        super().__init__(application=app)
        # Set the title and default size of the window
        self.set_title("Rclone Settings")
        self.set_default_size(800, 600)

        # Define the path for the SQLite database in the user's config directory
        self.db_path: str = os.path.join(os.path.expanduser("~"), ".config", "rclone_settings.db")
        # Call the method to set up the database and tables
        self.init_database()

        # Create a main vertical box container with 10px spacing between items
        main_box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10)
        # Set this box as the main child of the window
        self.set_child(main_box)

        # Create a header bar, which is like a custom title bar
        header_bar = Gtk.HeaderBar()
        # Set it as the window's title bar
        self.set_titlebar(header_bar)

        # Create a label with a descriptive text
        label = Gtk.Label(label="Rclone Remote Selection and Directory Listing")
        # Add the label to our main vertical box
        main_box.append(label)

        # If a custom function for getting remotes wasn't provided, use the default one
        if get_remotes_func is None:
            get_remotes_func = get_rclone_remotes
        # Call the function to get the list of rclone remotes
        self.remotes: dict[str, RemoteDict] = get_remotes_func()

        # Create a dropdown menu (ComboBoxText) for remote selection
        self.remote_combo = Gtk.ComboBoxText()
        # Add a placeholder item that appears first
        self.remote_combo.append_text("Select a remote")

        # Check if any remotes were found
        if self.remotes:
            # If so, loop through them and add each remote name to the dropdown
            for remote_name in self.remotes.keys():
                self.remote_combo.append_text(remote_name)
        else:
            # If not, add a message indicating no remotes are configured
            self.remote_combo.append_text("No remotes configured")

        # Connect the 'changed' signal of the dropdown to our callback method.
        # This means `on_remote_selected` will be called whenever the user selects an item.
        self.remote_combo.connect("changed", self.on_remote_selected)
        # Add the dropdown to the main box
        main_box.append(self.remote_combo)

        # Create a label that will show details about the selected remote
        self.selected_remote_label = Gtk.Label()
        # Add it to the main box
        main_box.append(self.selected_remote_label)

        # Create a TreeStore, which is the data model for our directory tree.
        # It will have three columns: a boolean for the checkbox, a string for the name,
        # and a string for the path.
        self.tree_store = Gtk.TreeStore(bool, str, str)

        # Create the TreeView widget, which is the visual component that displays the data
        # from the TreeStore.
        self.tree_view = Gtk.TreeView(model=self.tree_store)

        # Create a CellRendererToggle, which is a widget that can be toggled (a checkbox).
        toggle_renderer = Gtk.CellRendererToggle()
        # Connect its 'toggled' signal to our callback method `on_checkbox_toggled`.
        toggle_renderer.connect("toggled", self.on_checkbox_toggled)

        # Create the columns for the TreeView.
        # First column: a checkbox for selection.
        checkbox_column = Gtk.TreeViewColumn("Select", toggle_renderer, active=0)
        # Second column: a text cell for the item name.
        name_column = Gtk.TreeViewColumn("Name", Gtk.CellRendererText(), text=1)
        # Third column: a text cell for the item path.
        path_column = Gtk.TreeViewColumn("Path", Gtk.CellRendererText(), text=2)

        # Add the created columns to the TreeView.
        self.tree_view.append_column(checkbox_column)
        self.tree_view.append_column(name_column)
        self.tree_view.append_column(path_column)

        # Create a ScrolledWindow to contain the TreeView.
        # This provides scrollbars if the content is larger than the window.
        scrolled_window = Gtk.ScrolledWindow()
        # Add the TreeView inside the ScrolledWindow.
        scrolled_window.set_child(self.tree_view)
        # Allow the ScrolledWindow to expand vertically to fill available space.
        scrolled_window.set_vexpand(True)

        # Add the ScrolledWindow (containing the TreeView) to our main vertical box.
        main_box.append(scrolled_window)

    def init_database(self) -> None:
        """Initialize the SQLite database and create the necessary tables."""
        # Create the directory for the database file if it doesn't already exist.
        os.makedirs(os.path.dirname(self.db_path), exist_ok=True)
        # Connect to the SQLite database file. The `with` statement ensures the connection is closed.
        with sqlite3.connect(self.db_path) as conn:
            # Create a cursor object to execute SQL commands.
            cursor = conn.cursor()

            # Execute a SQL command to create the `selected_folders` table if it doesn't exist.
            # `id`: A unique, auto-incrementing number for each row.
            # `remote_name`, `folder_path`: The remote and path for the selection.
            # `selected`: A boolean (0 or 1) indicating if the folder is selected.
            # `UNIQUE(remote_name, folder_path)`: Ensures no duplicate rows for the same folder.
            cursor.execute("""
                CREATE TABLE IF NOT EXISTS selected_folders (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    remote_name TEXT NOT NULL,
                    folder_path TEXT NOT NULL,
                    selected BOOLEAN NOT NULL DEFAULT 0,
                    UNIQUE(remote_name, folder_path)
                )
            """)

    def get_selected_folders(self, remote_name: str) -> list[str]:
        """Get the list of selected folder paths for a specific remote from the database.

        Args:
            remote_name: The name of the remote.

        Returns:
            A list of folder paths that are marked as selected for the given remote.
        """
        # Connect to the database.
        with sqlite3.connect(self.db_path) as conn:
            cursor = conn.cursor()
            # Execute a SELECT query to get all folder paths for a given remote that are selected.
            # Using `?` is a placeholder for the `remote_name` to prevent SQL injection.
            cursor.execute(
                "SELECT folder_path FROM selected_folders WHERE remote_name = ? AND selected = 1",
                (remote_name,),
            )
            # Fetch all resulting rows from the query.
            rows = cursor.fetchall()
            # Use a list comprehension to create a list of folder paths from the rows.
            # Each `row` is a tuple, e.g., ('/path/to/folder',), so we take the first element `row[0]`.
            return [row[0] for row in rows]

    def update_folder_selection(self, remote_name: str, folder_path: str, selected: bool) -> None:
        """Update or insert the selection state of a folder in the database.

        Args:
            remote_name: The name of the remote.
            folder_path: The path of the folder.
            selected: The new selection state (True for selected, False for not).
        """
        with sqlite3.connect(self.db_path) as conn:
            cursor = conn.cursor()
            # This is an "UPSERT" operation. It tries to INSERT a new row.
            # If the INSERT fails because of the UNIQUE constraint (remote_name, folder_path),
            # it performs an UPDATE instead.
            # `excluded.selected`: In the case of a conflict, this refers to the `selected` value
            # that was about to be inserted.
            cursor.execute(
                """
                INSERT INTO selected_folders (remote_name, folder_path, selected)
                VALUES (?, ?, ?)
                ON CONFLICT(remote_name, folder_path) DO UPDATE SET selected = excluded.selected
            """,
                (remote_name, folder_path, selected),
            )

    def on_remote_selected(self, combo: Gtk.ComboBoxText) -> None:
        """Callback function triggered when a remote is selected from the dropdown.

        This function updates the UI to display the directory tree for the
        selected remote.

        Args:
            combo: The ComboBoxText widget that triggered the event.
        """
        # Get the index of the currently selected item.
        selected_index = combo.get_active()
        # Index 0 is our placeholder "Select a remote", so we only act on other selections.
        if selected_index > 0:
            # Get the text of the selected item.
            remote_name = combo.get_active_text()
            # Make sure the selected text is a valid remote we know about.
            if remote_name and remote_name in self.remotes:
                # Get the type of the remote (e.g., 'drive', 's3').
                remote_type = self.remotes[remote_name]["type"]
                # Update the label to show the selected remote and its type.
                self.selected_remote_label.set_text(f"Selected remote: {remote_name} (Type: {remote_type})")

                # Clear the TreeStore to remove the old directory listing.
                self.tree_store.clear()

                # Fetch the directory listing for the selected remote.
                directory_tree = get_remote_directory_tree(remote_name)

                # Get the list of folders that the user has previously selected and saved.
                selected_paths = self.get_selected_folders(remote_name)

                # Loop through each item in the fetched directory tree.
                for item in directory_tree:
                    # Check if the current item's path is in our list of selected paths.
                    is_selected = item["Path"] in selected_paths
                    # Append a new row to the TreeStore with the checkbox state, name, and path.
                    self.tree_store.append(None, [is_selected, item["Name"], item["Path"]])
            else:
                # If the selection is somehow invalid, reset the label.
                self.selected_remote_label.set_text("No remote selected")
        else:
            # If the user selects the placeholder, reset the label.
            self.selected_remote_label.set_text("No remote selected")

    def on_checkbox_toggled(self, _widget: Gtk.CellRendererToggle, path: str) -> None:
        """Callback function triggered when a checkbox in the tree view is toggled.

        This function updates the state in the TreeStore and persists the
        change to the SQLite database.

        Args:
            _widget: The CellRendererToggle widget that was toggled.
            path: The string representation of the path to the toggled row.
        """
        # Convert the string path to a TreeIter, which is a pointer to the row.
        tree_iter = self.tree_store.get_iter_from_string(path)
        # If the path is invalid, the iterator will be None.
        if tree_iter is None:
            return

        # Get the current value of the checkbox (column 0).
        current_value = cast(bool, self.tree_store.get_value(tree_iter, 0))
        # Calculate the new value by inverting the current one.
        new_value = not current_value

        # Update the value of the checkbox in the TreeStore model.
        # This will visually update the checkbox in the TreeView.
        self.tree_store.set(tree_iter, 0, new_value)  # type: ignore[no-untyped-call]

        # Get the currently selected remote name from the dropdown.
        remote_name = self.remote_combo.get_active_text()
        # Get the folder path from the toggled row (column 2).
        folder_path = cast(str, self.tree_store.get_value(tree_iter, 2))

        # If we have a valid remote name and folder path, save the change to the database.
        if remote_name and folder_path:
            self.update_folder_selection(remote_name, folder_path, new_value)


# This function is called when the application is first activated.
def on_activate(app: Gtk.Application) -> None:
    """Activate the application and show the main window.

    This function is called when the application is launched.

    Args:
        app: The Gtk Application instance.
    """
    # Create an instance of our main window.
    win = RcloneSettingsWindow(app=app)
    # Show the window to the user.
    win.present()


# This is the main entry point of our script.
def main() -> None:
    """Main entry point for the application.

    This function creates the GTK application, connects the activate signal,
    and runs the application.
    """
    # Create a Gtk.Application instance.
    # The application_id is a unique identifier for the application, used by the OS.
    app = Gtk.Application(application_id="com.github.rclone-desktop-integration.rclone-settings")
    # Connect the 'activate' signal to our `on_activate` function.
    # The 'activate' signal is emitted when the application is launched with no files.
    app.connect("activate", on_activate)
    # Start the GTK main loop. This will block until the application is closed.
    app.run(None)


# This is a standard Python construct.
# The code inside this block will only run when the script is executed directly,
# not when it's imported as a module into another script.
if __name__ == "__main__":
    # Call the main function to start the application.
    main()
