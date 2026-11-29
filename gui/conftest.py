"""Pytest configuration file with GTK stub setup for GUI tests.

This ensures that GTK stubs are set up before any test modules are imported.
"""

import sys

# Import the stub classes
from gui.test_main import _GiStub, _RepositoryModule

# Set up the GTK stubs before any test modules are imported
sys.modules["gi"] = _GiStub()
sys.modules["gi.repository"] = _RepositoryModule()

print("GTK stubs set up in conftest.py")
