# Rclone VFS Native Integration for Linux

A collection of file manager extensions (Nemo, Dolphin, Nautilus) that provide a native "Files On-Demand" experience for rclone mounts, similar to OneDrive on Windows.

---

## Features

- ✅ **Real-time status icons:** See which files are offline, online-only, or syncing.
- ⬇️ **On-demand downloading:** Files are downloaded only when you access them.
- 🗑️ **Free up local disk space:** Automatically offload files to the cloud, freeing up local disk space.
- ⚙️ **Selective Sync GUI:** Easily configure which folders to sync for each rclone remote.

## Installation

[WIP]

## Usage

### GUI Application
The project now includes a standalone GUI application for configuring rclone remotes and selecting directories for synchronization. To run the GUI:

```bash
python gui/main.py
```

For the file manager extensions to work, you must run your `rclone mount` command with the remote control (`--rc`) flag enabled:

```bash
rclone mount myremote: /path/to/mount --vfs-cache-mode full --rc
```
---

## Contributing
We welcome contributions! Please read our CONTRIBUTING file for details on our code of conduct and the process for submitting pull requests.

---

## License
This project is licensed under the AGPL v3.0 License - see the [LICENSE](LICENSE) file for details.
