# rclone-desktop-integration

A local-first desktop app for Linux (the "VFS Observatory") that shows the live state of your [rclone](https://rclone.org/) VFS mounts — which files are local, remote-only, partial, uploading, or in error — and manages remotes and transfers through rclone's own remote-control (RC) API. Rclone stays the source of truth for configuration, cache, and transfers; this app adds a graphical panel and file-manager integration on top of it.

> **Status:** pre-release (alpha line). Packages are published as GitHub pre-releases; expect changes between releases.

## What it does

- **Status panel** — follow the canonical state of chosen paths inside your mounts, refreshed automatically while the app runs. Paths that cannot be reached are shown as such, never dressed up as current.
- **Remote manager** — list, create, update, and remove rclone remotes, and mount/unmount them, through the RC API. Mounting is performed by rclone itself, under the mount root described below.
- **Transfers panel** — see transfers in progress (with speed and ETA when rclone reports them), stop an individual transfer, and review what finished or failed during this session.
- **File-manager emblems and actions** — compatible file managers show a status emblem next to files in your mounts, with actions to refresh, create a public link (only when the remote backend exposes that capability), or copy files to a destination you pick inside the app. The file-manager side only talks to the running app over a local socket; it never contacts rclone directly and never holds your credentials.

## What it does not do

- It is **not rclone**. Install rclone first (see [rclone's installation page](https://rclone.org/install/)); this app connects to a running rclone RC daemon.
- It does **not sync folders automatically**, free up disk space, or pin files for offline use. Copying, moving, and syncing remain rclone operations; the app exposes explicit actions, not a sync engine. On-demand download and VFS caching are rclone mount behaviour (`--vfs-cache-mode`), not features of this app.

## Install (Linux)

Download the package for your distribution family from the [project releases page](https://github.com/lfgranja/rclone-desktop-integration/releases):

- Debian/Ubuntu family: the `.deb` asset (amd64) — `sudo apt install ./<downloaded-file>.deb`
- Fedora/RHEL family: the `.rpm` asset (x86_64) — `sudo dnf install ./<downloaded-file>.rpm`

The packages include the file-manager plugins described below. Other distributions or architectures are not published yet; build from source instead (see [Development](#development)).

## Before first launch (required setup)

The app talks to rclone over an **authenticated loopback** RC endpoint and will not open its main panel without its credential. If the credential or endpoint is missing/invalid, the app opens a read-only first-run diagnostics panel instead of exiting: it lists what is missing (rclone binary, credential env/file, endpoint, daemon port) with the exact external commands to fix each item, and re-checks on demand. The panel offers in-app fixes where it can (install rclone, generate the RC credential, start/stop the daemon it supervises) and shows the exact manual commands otherwise; it never elevates privileges, and it never stops a daemon it did not start. Two things are mandatory:

1. **Run rclone's RC daemon on loopback, with authentication.** The app's default endpoint is `http://127.0.0.1:5572`. For example:

   ```bash
   rclone rcd --rc-addr 127.0.0.1:5572 --rc-user "$RC_USER" --rc-pass "$RC_PASS"
   ```

   Read the [rclone RC security notes](https://rclone.org/rc/) before exposing anything: RC access is comparable to shell access on the host. Keep it on loopback with auth — a bare `--rc` flag, a non-loopback bind, or `--rc-no-auth` is **not** a supported way to run this app.

2. **Point the app at its credential file.** Set `RCLONE_CREDENTIAL_ROOT` to a directory you control (for example `~/.config/rclone-desktop-integration`) containing a file named `rclone-rc`. Its content must be exactly `username:password` in UTF-8 — **with no trailing newline**, because the app does not trim the file (an editor-added newline becomes part of the password). Create it without one, for example:

   ```bash
   export RCLONE_CREDENTIAL_ROOT="$HOME/.config/rclone-desktop-integration"
   mkdir -p "$RCLONE_CREDENTIAL_ROOT"
   printf '%s' "$RC_USER:$RC_PASS" > "$RCLONE_CREDENTIAL_ROOT/rclone-rc"
   chmod 600 "$RCLONE_CREDENTIAL_ROOT/rclone-rc"
   ```

   The file must be readable by you only: the app refuses credential files that are accessible to group or others. Without `RCLONE_CREDENTIAL_ROOT` the app opens only the diagnostics panel described above — fix the steps in a terminal, click "Verificar de novo", then close and reopen the app. Never commit that file.

Optional variables:

| Variable | Default | Meaning |
|---|---|---|
| `RCLONE_RC_ENDPOINT` | `http://127.0.0.1:5572` | RC endpoint. Loopback only; the app rejects anything else before connecting. |
| `RCLONE_DESKTOP_MOUNT_ROOT` | `/mnt/rclone` | Root under which the app mounts remotes via rclone. |
| `RCLONE_RC_CONTRACT` | `fork` | Status-contract flavour (`fork` or `upstream`); invalid values fall back to `fork`. |
| `XDG_RUNTIME_DIR` | — (set by your login session) | Required for file-manager emblems/actions. Without it the app still runs, but publishes no emblems and offers no file-manager actions. |

Then launch the app and add the paths you want to watch to the status panel — or mount a remote from the Remote manager and add its mount path.

## File-manager integration

From the app's overlay setup you can install or remove the integration for your file manager:

- **Nautilus, Nemo, Caja** — a Python extension embedded in the app binary; enabling it needs no separate download.
- **Dolphin** — a C++ plugin shipped inside the packages above.

Emblems are short-lived snapshots published by the running app (refreshed every few seconds), so there are no emblems and no file-manager actions while the app is closed. Log out and back in, or restart the file manager, after installing or removing an integration.

## Limitations

- **Alpha software.** Releases are pre-releases; interfaces and behaviour may change without notice.
- **Linux only, for now.** macOS, Windows, and Android support are goals in the project specs but are not shipped builds.
- **Dolphin on untested setups.** The Dolphin plugin is packaged and checked at library level on Fedora 44/45 (Qt 6.11/6.12); loading inside the Dolphin GUI on other Qt/KDE versions is unverified and may fail.
- **Cloud remotes.** rclone can mount many cloud providers, but every provider has not been verified end-to-end with this app. If a remote misbehaves, please report it (see [Help and contributing](#help-and-contributing)).
- **No offline mode.** With rclone stopped, the panel reports paths as unavailable/disconnected rather than showing stale state as current.

## Repository layout

- `apps/desktop/` — the Svelte 5 frontend and the Tauri 2 bridge (`src-tauri/`) that ships as the desktop app.
- `libs/domain/`, `libs/infra/` — the pure Rust domain (status model, ports) and its adapters (RC client, overlay projection and broker, storage).
- `shell_integration/` — the file-manager payloads: the Python extension and the Dolphin C++ plugin.
- `specs/` — the feature specifications this product is built against.

The older Python/GTK tree (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`) is legacy code kept for reference; it is not part of the shipped app and is not maintained as a supported GUI.

## Development

Prerequisites: a Rust toolchain (the repo pins its version in `rust-toolchain.toml`), Node.js, and the [Tauri Linux prerequisites](https://v2.tauri.app/start/prerequisites/) for your distribution.

```bash
npm --prefix apps/desktop ci        # this project uses npm; do not use pnpm/yarn/bun
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
bash verify.sh                      # repo gate; note it does not cover the Tauri crate above
```

To explore the UI without a running daemon, start the frontend (`npm --prefix apps/desktop run dev`) and open it with `?mock=1` appended to the URL. Mock mode is for development and end-to-end tests only; the packaged app never falls back to it.

## Help and contributing

- Report bugs and request features on the [project issues page](https://github.com/lfgranja/rclone-desktop-integration/issues). Include your distribution, file manager, rclone version, and what you expected to see.
- Before opening a pull request, read [CONTRIBUTING.md](CONTRIBUTING.md). Development targets the `dev` branch.

## License

This project is licensed under the GNU Affero General Public License v3.0 — see [LICENSE](LICENSE). Rclone itself is a separate project under the MIT license; see [rclone.org](https://rclone.org/) for its terms.
