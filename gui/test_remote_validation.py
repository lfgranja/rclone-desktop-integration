"""Tests for the remote validation module."""

import unittest
from gui.remote_validation import validate_remote_name, sanitize_remote_path


class TestRemoteValidation(unittest.TestCase):
    """Test cases for remote validation functions."""

    def test_valid_remote_names(self):
        """Test that valid remote names are accepted."""
        valid_names = [
            "remote",
            "remote123",
            "remote_name",
            "remote-name",
            "remote.name",
            "Remote.Name123",
            "a",  # Single character
            "a" * 100,  # Maximum length
        ]
        
        for name in valid_names:
            with self.subTest(name=name):
                self.assertEqual(validate_remote_name(name), name)

    def test_invalid_remote_names(self):
        """Test that invalid remote names are rejected."""
        invalid_names = [
            "",  # Empty string
            ".remote",  # Starts with dot
            "-remote",  # Starts with hyphen
            "remote$",  # Invalid character
            "remote name",  # Space
            "remote/name",  # Slash
            "a" * 101,  # Too long
        ]
        
        for name in invalid_names:
            with self.subTest(name=name):
                self.assertIsNone(validate_remote_name(name))

    def test_sanitize_remote_path(self):
        """Test that remote paths are properly sanitized."""
        test_cases = [
            ("remote", "", "remote:"),
            ("remote", "path", "remote:/path"),
            ("remote", "/path", "remote:/path"),
            ("Remote.Name", "sub/path", "Remote.Name:/sub/path"),
        ]
        
        for remote_name, path, expected in test_cases:
            with self.subTest(remote_name=remote_name, path=path):
                self.assertEqual(sanitize_remote_path(remote_name, path), expected)

    def test_sanitize_invalid_remote_raises_error(self):
        """Test that sanitizing an invalid remote name raises an error."""
        with self.assertRaises(ValueError):
            sanitize_remote_path(".invalid", "path")


if __name__ == "__main__":
    unittest.main()