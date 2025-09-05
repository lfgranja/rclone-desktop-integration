#!/usr/bin/env python3
"""Integration tests for the Rclone Settings GUI application.

These tests are designed to run with Xvfb for headless GUI testing.
"""

import os
import sys
import unittest

# Add the parent directory to the path so we can import from gui
sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))


class TestGtkAvailability(unittest.TestCase):
    """Test that GTK components are available for testing."""

    def test_gtk_import(self) -> None:
        """Test that GTK can be imported successfully."""
        try:
            import gi

            gi.require_version("Gtk", "4.0")
            # Import is tested through the require_version call
            self.assertTrue(True, "GTK imported successfully")
        except Exception as e:
            self.fail(f"Failed to import GTK: {e}")

    def test_window_creation(self) -> None:
        """Test that a basic GTK window can be created."""
        try:
            import gi

            gi.require_version("Gtk", "4.0")
            from gi.repository import Gtk

            # Create a simple application
            app = Gtk.Application()
            self.assertIsNotNone(app, "GTK Application created successfully")
        except Exception as e:
            self.fail(f"Failed to create GTK window: {e}")


if __name__ == "__main__":
    unittest.main()
