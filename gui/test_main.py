#!/usr/bin/env python3
"""
Test module for the Rclone Settings GUI application.

This module contains unit tests for the functions and classes
in the main GUI application.
"""

import os
import sqlite3
import sys
import tempfile
import unittest
from unittest.mock import MagicMock, patch

# Add the parent directory to the path so we can import from gui
sys.path.insert(0, os.path.join(os.path.dirname(__file__), '..'))

# Import the functions directly to avoid import issues
from gui.main import get_rclone_remotes, get_remote_directory_tree


class TestRcloneCommands(unittest.TestCase):
    """Test cases for the rclone command functions."""

    @patch('subprocess.run')
    def test_get_rclone_remotes_success(self, mock_run):
        """Test that rclone config list command is called correctly and returns parsed JSON."""
        # Mock the subprocess result
        mock_result = MagicMock()
        mock_result.stdout = '{"remote1": "type1", "remote2": "type2"}'
        mock_result.stderr = ''
        mock_result.returncode = 0
        mock_run.return_value = mock_result
        
        # Call the function
        remotes = get_rclone_remotes()
        
        # Assertions
        mock_run.assert_called_once_with(
            ['rclone', 'config', 'list'], 
            capture_output=True, 
            text=True, 
            check=True
        )
        self.assertEqual(remotes, {"remote1": "type1", "remote2": "type2"})
        
    @patch('subprocess.run')
    def test_get_rclone_remotes_error(self, mock_run):
        """Test that function handles subprocess errors gracefully."""
        # Mock a subprocess error
        mock_run.side_effect = subprocess.CalledProcessError(1, ['rclone', 'config', 'list'])
        
        # Call the function
        remotes = get_rclone_remotes()
        
        # Assertions
        mock_run.assert_called_once_with(
            ['rclone', 'config', 'list'], 
            capture_output=True, 
            text=True, 
            check=True
        )
        self.assertEqual(remotes, {})
        
    @patch('subprocess.run')
    def test_get_rclone_remotes_json_error(self, mock_run):
        """Test that function handles JSON parsing errors gracefully."""
        # Mock the subprocess result with invalid JSON
        mock_result = MagicMock()
        mock_result.stdout = 'invalid json'
        mock_result.stderr = ''
        mock_result.returncode = 0
        mock_run.return_value = mock_result
        
        # Call the function
        remotes = get_rclone_remotes()
        
        # Assertions
        mock_run.assert_called_once_with(
            ['rclone', 'config', 'list'], 
            capture_output=True, 
            text=True, 
            check=True
        )
        self.assertEqual(remotes, {})
        
    @patch('subprocess.run')
    def test_get_remote_directory_tree_success(self, mock_run):
        """Test that rclone lsjson command is called correctly and returns parsed JSON."""
        # Mock the subprocess result
        mock_result = MagicMock()
        mock_result.stdout = '[{"Name": "dir1", "Path": "dir1"}, {"Name": "dir2", "Path": "dir2"}]'
        mock_result.stderr = ''
        mock_result.returncode = 0
        mock_run.return_value = mock_result
        
        # Call the function
        directory_tree = get_remote_directory_tree("remote1")
        
        # Assertions
        mock_run.assert_called_once_with(
            ['rclone', 'lsjson', 'remote1:', '--dirs-only'], 
            capture_output=True, 
            text=True, 
            check=True
        )
        self.assertEqual(directory_tree, [{"Name": "dir1", "Path": "dir1"}, {"Name": "dir2", "Path": "dir2"}])
        
    @patch('subprocess.run')
    def test_get_remote_directory_tree_error(self, mock_run):
        """Test that function handles subprocess errors gracefully."""
        # Mock a subprocess error
        mock_run.side_effect = subprocess.CalledProcessError(1, ['rclone', 'lsjson', 'remote1:', '--dirs-only'])
        
        # Call the function
        directory_tree = get_remote_directory_tree("remote1")
        
        # Assertions
        mock_run.assert_called_once_with(
            ['rclone', 'lsjson', 'remote1:', '--dirs-only'], 
            capture_output=True, 
            text=True, 
            check=True
        )
        self.assertEqual(directory_tree, [])
        
    @patch('subprocess.run')
    def test_get_remote_directory_tree_json_error(self, mock_run):
        """Test that function handles JSON parsing errors gracefully."""
        # Mock the subprocess result with invalid JSON
        mock_result = MagicMock()
        mock_result.stdout = 'invalid json'
        mock_result.stderr = ''
        mock_result.returncode = 0
        mock_run.return_value = mock_result
        
        # Call the function
        directory_tree = get_remote_directory_tree("remote1")
        
        # Assertions
        mock_run.assert_called_once_with(
            ['rclone', 'lsjson', 'remote1:', '--dirs-only'], 
            capture_output=True, 
            text=True, 
            check=True
        )
        self.assertEqual(directory_tree, [])


class TestRcloneSettingsWindow(unittest.TestCase):
    """Test cases for the RcloneSettingsWindow class."""

    def test_on_remote_selected_with_valid_remote(self):
        """Test on_remote_selected with a valid remote selection."""
        # Create a mock combo box
        mock_combo = MagicMock()
        mock_combo.get_active.return_value = 0
        mock_combo.get_active_text.return_value = "remote1"
        
        # Create a mock label
        mock_label = MagicMock()
        
        # Create a mock tree store
        mock_tree_store = MagicMock()
        
        # Create a mock window instance
        from gui.main import RcloneSettingsWindow
        mock_window = MagicMock(spec=RcloneSettingsWindow)
        mock_window.remotes = {"remote1": "type1", "remote2": "type2"}
        mock_window.selected_remote_label = mock_label
        mock_window.tree_store = mock_tree_store
        
        # Patch the get_remote_directory_tree function
        with patch('gui.main.get_remote_directory_tree') as mock_get_tree:
            mock_get_tree.return_value = [{"Name": "dir1", "Path": "dir1"}, {"Name": "dir2", "Path": "dir2"}]
            
            # Call the method
            RcloneSettingsWindow.on_remote_selected(mock_window, mock_combo)
            
            # Assertions
            mock_label.set_text.assert_called_once_with("Selected remote: remote1 (Type: type1)")
            mock_tree_store.clear.assert_called_once()
            mock_get_tree.assert_called_once_with("remote1")
            # Note: We're not checking the append calls here as they would require more complex mocking
            
    def test_on_checkbox_toggled(self):
        """Test on_checkbox_toggled method."""
        # Create a mock tree store
        mock_tree_store = MagicMock()
        mock_iter = MagicMock()
        
        # Set up the mock to return the iterator and current value
        mock_tree_store.get_iter.return_value = mock_iter
        mock_tree_store.get_value.return_value = False
        
        # Create a mock window instance
        from gui.main import RcloneSettingsWindow
        mock_window = MagicMock(spec=RcloneSettingsWindow)
        mock_window.tree_store = mock_tree_store
        
        # Call the method
        RcloneSettingsWindow.on_checkbox_toggled(mock_window, "0")
        
        # Assertions
        mock_tree_store.get_iter.assert_called_once_with("0")
        mock_tree_store.get_value.assert_called_once_with(mock_iter, 0)
        mock_tree_store.set_value.assert_called_once_with(mock_iter, 0, True)
        
    def test_init_database(self):
        """Test that the database is initialized correctly."""
        # Create a temporary database file
        with tempfile.NamedTemporaryFile(suffix='.db', delete=False) as tmp_file:
            db_path = tmp_file.name
            
        # Create a mock window instance
        from gui.main import RcloneSettingsWindow
        with patch.object(RcloneSettingsWindow, '__init__', return_value=None):
            window = RcloneSettingsWindow()
            window.db_path = db_path
            
            # Call the method
            window.init_database()
            
            # Check that the table was created
            conn = sqlite3.connect(db_path)
            cursor = conn.cursor()
            cursor.execute("SELECT name FROM sqlite_master WHERE type='table' AND name='selected_folders'")
            result = cursor.fetchone()
            conn.close()
            
            # Assertions
            self.assertIsNotNone(result)
            
            # Clean up
            os.unlink(db_path)


if __name__ == '__main__':
    unittest.main()
