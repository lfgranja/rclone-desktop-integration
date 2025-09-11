# Alternative GTK Testing Strategies

This document explores various approaches for testing GTK applications beyond traditional mocking.

## 1. Headless X Server (Xvfb)

### Xvfb in CI
Use Xvfb to run tests in a headless environment:

```bash
# Install Xvfb
sudo apt-get install xvfb

# Run tests with Xvfb
xvfb-run -a -- python -m pytest
```

### GitHub Actions Integration
```yaml
- name: Run tests with Xvfb
  run: |
    sudo apt-get install xvfb
    xvfb-run -a -- bash scripts/run_tests.sh
```

## 2. Specialized GUI Testing Frameworks

### Dogtail
Dogtail is a GUI testing tool that uses AT-SPI to communicate with applications:

```python
from dogtail.tree import root

# Start the application
app = root.application('my-gtk-app')

# Interact with UI elements
button = app.button('OK')
button.click()
```

### LDTP (Linux Desktop Testing Project)
LDTP provides a cross-platform GUI testing framework:

```python
from ldtp import *

# Start application
launchapp('my-gtk-app')

# Click button
click('btnOK')
```

## 3. Architecture Refactoring

### MVP Pattern
Separate business logic from UI concerns:

```python
class Presenter:
    def __init__(self, view, model):
        self.view = view
        self.model = model
        
    def on_remote_selected(self, remote_name):
        # Business logic here
        directories = self.model.get_directories(remote_name)
        self.view.update_directory_tree(directories)
        
class Model:
    def get_directories(self, remote_name):
        # Data retrieval logic
        return fetch_remote_directories(remote_name)
        
class View:
    def update_directory_tree(self, directories):
        # UI update logic
        for directory in directories:
            self.tree_store.append(None, [False, directory['name'], directory['path']])
```

### Dependency Injection
Use dependency injection to make components testable:

```python
class RcloneSettingsWindow:
    def __init__(self, app, get_remotes_func=None):
        if get_remotes_func is None:
            get_remotes_func = get_rclone_remotes
        self.get_remotes_func = get_remotes_func
```

## 4. Advanced Mocking Libraries

### Pytest-Mock with Complex Stubs
Create more sophisticated stubs for complex interactions:

```python
@pytest.fixture
def mock_gtk_tree_store():
    with patch('gi.repository.Gtk.TreeStore') as mock_store:
        mock_store.return_value = MagicMock()
        yield mock_store

def test_directory_tree_population(mock_gtk_tree_store):
    # Test with complex mock
    window = RcloneSettingsWindow(app)
    window.populate_directory_tree([
        {'name': 'dir1', 'path': 'dir1'},
        {'name': 'dir2', 'path': 'dir2'}
    ])
    
    # Verify complex interactions
    assert mock_gtk_tree_store.return_value.append.call_count == 2
```

## 5. Integration Testing with Real Components

### Testing with Temporary Directories
Use temporary directories for testing file operations:

```python
import tempfile
import os

def test_database_operations():
    with tempfile.TemporaryDirectory() as temp_dir:
        db_path = os.path.join(temp_dir, 'test.db')
        window = RcloneSettingsWindow(app)
        window.db_path = db_path
        
        # Test database operations
        window.init_database()
        # ... additional tests
        
        # Database file is automatically cleaned up
```

## 6. Event-Driven Testing

### Testing Asynchronous Operations
Test asynchronous operations with proper event handling:

```python
import asyncio
from unittest.mock import AsyncMock

@pytest.mark.asyncio
async def test_async_directory_fetch():
    with patch('gui.main.get_remote_directory_tree', new=AsyncMock()) as mock_fetch:
        mock_fetch.return_value = [
            {'Name': 'dir1', 'Path': 'dir1'},
            {'Name': 'dir2', 'Path': 'dir2'}
        ]
        
        window = RcloneSettingsWindow(app)
        await window.fetch_directories_async('test_remote')
        
        mock_fetch.assert_called_once_with('test_remote')
```

## 7. Container-Based Testing

### Docker with GUI Testing Environment
Create a container with all necessary dependencies:

```dockerfile
FROM ubuntu:20.04

RUN apt-get update && apt-get install -y \
    python3 \
    python3-pip \
    libgirepository1.0-dev \
    gcc \
    libcairo2-dev \
    pkg-config \
    python3-dev \
    gir1.2-gtk-4.0 \
    xvfb

# Copy and install application
COPY . /app
WORKDIR /app
RUN pip3 install -r requirements.txt

# Run tests with Xvfb
CMD ["xvfb-run", "-a", "python3", "-m", "pytest"]
```

## 8. Snapshot Testing

### UI State Verification
Capture and compare UI states:

```python
def test_ui_state_after_remote_selection():
    window = create_test_window()

    # Perform action
    window.select_remote("test_remote")

    # Capture UI state
    ui_state = capture_ui_state(window)

    # Compare with expected state
    expected_state = load_expected_state("remote_selected")
    assert ui_state == expected_state
```

## Recommendations

1. **Immediate Solution**: Use Xvfb in CI to run integration tests with real GTK components
2. **Medium-term**: Refactor to MVP pattern to separate business logic from UI concerns
3. **Long-term**: Consider specialized GUI testing frameworks for comprehensive testing