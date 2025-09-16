# Rclone VFS Native Integration for Linux

This project provides a collection of tools and libraries to enhance the experience of using rclone VFS mounts on Linux, aiming to create a "files on-demand" feature similar to OneDrive on Windows or Dropbox on macOS. It includes file manager extensions for native integration and a GUI for easy configuration.

---

## 🌟 Features

- ✅ **Real-time Status Icons:** Instantly see the status of your files and folders (offline, online-only, or syncing) directly in your file manager.
- ⬇️ **On-Demand Downloading:** Files are downloaded only when you need them, saving local disk space and bandwidth.
- 🗑️ **Free Up Local Disk Space:** Offload files to the cloud with a single click, keeping your local drive clean.
- ⚙️ **Selective Sync GUI:** A user-friendly graphical interface to manage your rclone remotes and choose which directories to sync.

---

## 🔧 Installation

### Prerequisites

- **Python 3.8+**
- **rclone** (must be installed and configured)
- **GTK4** libraries for the GUI application. On Debian/Ubuntu, you can install them with:
  ```bash
  sudo apt-get update
  sudo apt-get install -y libcairo2-dev libgirepository1.0-dev
  ```

### Setup

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/your-username/rclone-vfs-native-integration.git
    cd rclone-vfs-native-integration
    ```

2.  **Create a virtual environment and install dependencies:**
    This project uses `uv` for environment management.
    ```bash
    # Create the virtual environment
    uv venv

    # Activate the environment
    source .venv/bin/activate

    # Install dependencies
    uv pip install -r requirements-uv.txt
    ```

---

## 🚀 Usage

### 1. Running the Rclone Mount

For the extensions and GUI to work, you must run your `rclone mount` with the Remote Control (`--rc`) flag enabled and set the VFS cache mode to `full`.

```bash
rclone mount myremote: /path/to/mount \
  --vfs-cache-mode full \
  --rc
```

- `myremote:`: The name of your configured rclone remote.
- `/path/to/mount`: The local directory where the remote will be mounted.

### 2. GUI Application

The GUI application allows you to configure your rclone remotes and select which directories to sync.

To run the GUI:
```bash
python3 gui/main.py
```

From the GUI, you can:
- Select a configured rclone remote.
- View the directory tree of the selected remote.
- Choose which folders to keep synced locally.

### 3. File Manager Extensions

This project is designed to be extended with file manager integrations (e.g., for Nautilus, Dolphin, or Nemo). These extensions provide context menu options and status emblems directly in your file manager.

**(Note: The file manager extensions are currently under development.)**

---

## 🏗️ Project Structure

This repository is organized into several key components:

- **`gui/`**: Contains the source code for the GTK4-based GUI application for managing rclone remotes and sync settings.
- **`rclone-vfs-native-library/`**: A library for interacting with rclone VFS mounts via the rclone RC API. This is used by the file manager extensions to get file status and trigger actions.
- **`rclone_rc_client/`**: A low-level asynchronous client for the Rclone RC API, which provides a foundation for the other components.
- **`scripts/`**: Includes utility scripts for development and maintenance.

---

## 🤝 Contributing

We welcome contributions! Please see our `CONTRIBUTING.md` file for details on our code of conduct and the process for submitting pull requests.

---

## 📄 License

This project is licensed under the AGPL v3.0 License. See the [LICENSE](LICENSE) file for more details.
