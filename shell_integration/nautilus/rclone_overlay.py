# SPDX-License-Identifier: MIT
"""rclone-desktop-integration file-manager overlay (Nautilus/Nemo/Caja).

Thin shell extension: reads the ephemeral projection published by the app
(ADR 0005) and answers from a small in-memory cache. It never queries rclone,
never reads credentials, never blocks on network, and never follows a symlink
at the projection path. (Spec 005 menu activation is the one exception: it may
spawn a clipboard helper — wl-copy/xclip — on the public-link path only.)

Trust boundary: the projection is written by the same user in a 0700 runtime
directory as a 0600 file. This extension validates the snapshot contract
(schema, freshness, roots, monotonic generation) so a stale or malformed file
cannot paint outside the advertised roots. A same-UID process can still forge
that file - and could already read the user's files by other means - so the
defence here is accident containment, not protection from the account owner.
"""

from __future__ import annotations

import json
import os
import stat as stat_module
import time
import weakref
from typing import Dict, List, Optional

MAX_PROJECTION_BYTES = 4 * 1024 * 1024
# The shell asks for a badge per visible file and repaints often; one open +
# fstat per file per repaint is wasteful on large folders. Stat at most every
# 100 ms per process; the TTL check still runs on every call.
STAT_INTERVAL_MS = 100
SCHEMA_VERSION = 1
KNOWN_BADGES = {"ok", "remote", "partial", "syncing", "error", "unavailable"}
EMBLEM_PREFIX = "rclone-"


def projection_path(runtime_dir: Optional[str] = None) -> Optional[str]:
    runtime = os.environ.get("XDG_RUNTIME_DIR") if runtime_dir is None else runtime_dir
    if not runtime:
        return None
    return os.path.join(runtime, "rclone-desktop-integration", "overlay-projection.json")


def normalize_path(path: str) -> Optional[str]:
    """Returns a lexically normalized absolute path, or None if not absolute."""
    if not isinstance(path, str) or not path.startswith("/"):
        return None
    return os.path.normpath(path)


def is_inside_roots(path: str, roots: List[str]) -> bool:
    normalized = normalize_path(path)
    if normalized is None:
        return False
    for root in roots:
        trimmed = normalize_path(root)
        if trimmed is None:
            continue
        if normalized == trimmed or normalized.startswith(trimmed.rstrip("/") + "/"):
            return True
    return False


class ProjectionCache:
    def __init__(self, path: Optional[str] = None) -> None:
        self._path = projection_path() if path is None else path
        self._mtime_ns: Optional[int] = None
        self._size: Optional[int] = None
        self._ino: Optional[int] = None
        self._ctime_ns: Optional[int] = None
        self._last_generation: int = 0
        self._generated_at_ms: int = 0
        self._expires_at_ms: int = 0
        self._last_stat_ms: int = 0
        self._badges: Dict[str, str] = {}

    def clear(self) -> None:
        self._generated_at_ms = 0
        self._expires_at_ms = 0
        self._badges = {}

    def _reload_if_needed(self, now_ms: Optional[int] = None) -> None:
        if not self._path:
            self.clear()
            return
        now = int(time.time() * 1000) if now_ms is None else now_ms
        elapsed = now - self._last_stat_ms
        if 0 <= elapsed < STAT_INTERVAL_MS:
            # A recent attempt already answered; the cached TTL check in
            # badge_for still runs on every call. A negative delta means the
            # wall clock stepped backwards: stat now instead of freezing
            # until the clock catches up.
            return
        self._last_stat_ms = now
        try:
            # O_NOFOLLOW + O_NONBLOCK + regular-file check: a symlink must
            # not be followed, and a FIFO at the projection path must not
            # block the shell's UI thread (O_NONBLOCK is inert for regular
            # files, so the normal read path is unchanged).
            flags = os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_NONBLOCK", 0)
            fd = os.open(self._path, flags)
        except OSError:
            self._forget_stat()
            self.clear()
            return
        try:
            st = os.fstat(fd)
            if not stat_module.S_ISREG(st.st_mode) or st.st_size > MAX_PROJECTION_BYTES:
                self._forget_stat()
                self.clear()
                return
            key = (st.st_mtime_ns, st.st_size, st.st_ino, st.st_ctime_ns)
            if (self._mtime_ns, self._size, self._ino, self._ctime_ns) == key:
                return
            self._mtime_ns, self._size, self._ino, self._ctime_ns = key
            with os.fdopen(fd, "r", encoding="utf-8") as fh:
                fd = -1
                data = json.load(fh)
        except Exception:
            self.clear()
            return
        finally:
            if fd >= 0:
                try:
                    os.close(fd)
                except OSError:
                    pass
        self._load_data(data, now_ms)

    def _forget_stat(self) -> None:
        self._mtime_ns = None
        self._size = None
        self._ino = None
        self._ctime_ns = None

    def _load_data(self, data: object, now_ms: Optional[int] = None) -> None:
        if not isinstance(data, dict) or data.get("schemaVersion") != SCHEMA_VERSION:
            self.clear()
            return
        try:
            generated_at = int(data.get("generatedAtMs", 0))
            expires_at = int(data.get("expiresAtMs", 0))
            generation = int(data.get("generation", 0))
        except Exception:
            self.clear()
            return
        now = int(time.time() * 1000) if now_ms is None else now_ms
        if not (generated_at <= now <= expires_at):
            self.clear()
            return
        if generation < self._last_generation:
            self.clear()
            return
        roots = data.get("roots", [])
        entries = data.get("entries", [])
        if not isinstance(roots, list) or not isinstance(entries, list):
            self.clear()
            return
        roots = [r for r in roots if isinstance(r, str)]
        badges: Dict[str, str] = {}
        for entry in entries:
            if not isinstance(entry, dict):
                continue
            path_value = entry.get("path")
            badge = entry.get("badge")
            if not isinstance(path_value, str) or not isinstance(badge, str):
                continue
            if badge not in KNOWN_BADGES:
                continue
            if not is_inside_roots(path_value, roots):
                continue
            normalized = normalize_path(path_value)
            if normalized is None:
                continue
            badges[normalized] = badge
        self._last_generation = generation
        self._generated_at_ms = generated_at
        self._expires_at_ms = expires_at
        self._badges = badges

    def badge_for(self, local_path: str, now_ms: Optional[int] = None) -> Optional[str]:
        self._reload_if_needed(now_ms)
        now = int(time.time() * 1000) if now_ms is None else now_ms
        if not (self._generated_at_ms <= now <= self._expires_at_ms):
            return None
        badge = self._badges.get(local_path)
        if badge is None:
            return None
        return EMBLEM_PREFIX + badge


def namespace_from_comm(comm: str) -> Optional[str]:
    """Maps the importing process name to its GI namespace."""
    name = os.path.basename(comm.strip().lower())
    if name.startswith("nautilus"):
        return "Nautilus"
    if name.startswith("nemo"):
        return "Nemo"
    if name.startswith("caja"):
        return "Caja"
    return None


def _process_comm() -> Optional[str]:
    try:
        with open("/proc/self/comm", "r", encoding="utf-8") as fh:
            return fh.read()
    except OSError:
        return None


def _select_namespace() -> Optional[str]:
    # The importing process is authoritative: the same file is copied into the
    # nautilus-python/nemo-python/caja-python extension dirs, and those dirs
    # are often symlinked (so the path-based heuristic alone can pick the
    # wrong namespace on hosts with several typelibs installed).
    comm = _process_comm()
    if comm is not None:
        by_process = namespace_from_comm(comm)
        if by_process is not None:
            return by_process
    # Fallback: install location.
    here = os.path.realpath(__file__)
    if "nemo-python" in here:
        return "Nemo"
    if "caja-python" in here:
        return "Caja"
    if "nautilus-python" in here:
        return "Nautilus"
    # Fallback: probing (used by manual tests).
    for name in ("Nautilus", "Nemo", "Caja"):
        try:
            import gi

            versions = {"Nautilus": ["4.1", "4.0"], "Nemo": ["3.0"], "Caja": ["2.0"]}[name]
            for version in versions:
                try:
                    gi.require_version(name, version)
                    return name
                except ValueError:
                    continue
        except Exception:
            continue
    return None


def _load_file_manager():
    namespace = _select_namespace()
    if namespace is None:
        return None, None, None
    try:
        import gi
    except Exception:
        return None, None, namespace

    versions = {"Nautilus": ["4.1", "4.0"], "Nemo": ["3.0"], "Caja": ["2.0"]}[namespace]
    for version in versions:
        try:
            gi.require_version(namespace, version)
            mod = __import__("gi.repository." + namespace, fromlist=[namespace])
            fm = getattr(mod, namespace, mod)
            from gi.repository import GObject

            return fm, GObject, namespace
        except Exception:
            continue
    return None, None, namespace


FM, GObject, _NAMESPACE_LOADED = _load_file_manager()
_CACHE = ProjectionCache()
# FileInfo exposes add_emblem only (no per-emblem removal): when an emblem we
# painted must disappear, ask the shell to rebuild that file's info instead of
# guessing. The set is weak so closed windows do not leak.
_PAINTED: "weakref.WeakKeyDictionary[object, str]" = weakref.WeakKeyDictionary()


def update_file_info_with_cache(
    file,
    cache: ProjectionCache,
    painted: "weakref.WeakKeyDictionary[object, str]" = _PAINTED,
    now_ms: Optional[int] = None,
) -> None:
    """Apply rclone emblems based on the projection cache.

    Pure logic (no GI types) so it can be unit-tested with fake file objects.
    Any exception is swallowed; callers must never crash the file manager.
    Nautilus/Nemo expose `add_emblem` only, so a stale emblem is cleared via
    `invalidate_extension_info`, which rebuilds the info without our emblems.

    """
    if file.get_uri_scheme() != "file":
        return
    location = file.get_location()
    if location is None:
        return
    local_path = location.get_path()
    if not local_path:
        return
    badge = cache.badge_for(local_path, now_ms)
    previous = painted.get(file)
    if badge is None:
        if previous is not None:
            painted.pop(file, None)
            invalidate = getattr(file, "invalidate_extension_info", None)
            if invalidate is not None:
                invalidate()
        return
    painted[file] = badge
    if previous is not None and previous != badge:
        invalidate = getattr(file, "invalidate_extension_info", None)
        if invalidate is not None:
            invalidate()
    add = getattr(file, "add_emblem", None)
    if add is not None:
        add(badge)


def apply_update(file, cache: ProjectionCache) -> bool:
    """Runs the update and reports success; never raises into the shell."""
    try:
        update_file_info_with_cache(file, cache)
        return True
    except Exception:
        return False


# --- Spec 005 lite actions: broker client + menu logic (pure, GI-free) ---
#
# The broker is the app-side Unix-socket service from spec 005. This side
# sends only verbs + canonical paths and reads fixed protocol lines back;
# it never holds a credential, never probes the network beyond the local
# socket, and answers a missing/broken broker with no menu items at all.

MENU_VERB_LABELS = {
    "REFRESH": "Atualizar listagem",
    "PUBLICLINK": "Copiar link público",
    "DOWNLOAD_COPY": "Baixar cópia para…",
}
BROKER_TIMEOUT_S = 0.2
MAX_BROKER_BYTES = 64 * 1024


def broker_socket_path(runtime_dir: Optional[str] = None) -> Optional[str]:
    runtime = os.environ.get("XDG_RUNTIME_DIR") if runtime_dir is None else runtime_dir
    if not runtime:
        try:
            runtime = "/run/user/%d" % os.getuid()
        except AttributeError:
            return None
    return os.path.join(runtime, "rclone-desktop-integration", "broker.sock")


def parse_menu_reply(text: str) -> List[tuple]:
    """Parses `ITEM\t<verb>\t<enabled|disabled>` lines; malformed lines
    and unknown verbs are ignored so a partial reply still renders."""
    items = []
    for line in text.splitlines():
        fields = line.split("\t")
        if len(fields) != 3 or fields[0] != "ITEM":
            continue
        verb = fields[1]
        if verb not in MENU_VERB_LABELS or fields[2] not in ("enabled", "disabled"):
            continue
        items.append((verb, MENU_VERB_LABELS[verb], fields[2] == "enabled"))
    return items


def menu_items_for(paths: List[str], query) -> List[tuple]:
    """Builds (verb, label, sensitive) items from one broker MENU_ITEMS
    round-trip. Any failure or empty reply means no items — the shell
    shows exactly what the app currently gates on, nothing more."""
    if not paths:
        return []
    reply = query("MENU_ITEMS\t" + "\t".join(paths))
    if not reply:
        return []
    return parse_menu_reply(reply)


def broker_query(line: str, socket_path: Optional[str] = None, timeout: float = BROKER_TIMEOUT_S) -> Optional[str]:
    """Sends one protocol line to the broker and returns its reply text,
    or None on any failure (absent app, timeout, malformed socket)."""
    import socket as socket_module

    path = socket_path if socket_path is not None else broker_socket_path()
    if not path:
        return None
    sock = None
    try:
        deadline = time.monotonic() + timeout
        sock = socket_module.socket(socket_module.AF_UNIX, socket_module.SOCK_STREAM)
        sock.settimeout(timeout)
        sock.connect(path)
        sock.sendall((line + "\n").encode("utf-8"))
        chunks = []
        total = 0
        while total <= MAX_BROKER_BYTES:
            # Overall deadline, not just per-recv: a drip-feeding peer must
            # not hold the shell's UI thread past `timeout` in total.
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                return None
            sock.settimeout(remaining)
            data = sock.recv(4096)
            if not data:
                break
            chunks.append(data)
            total += len(data)
        return b"".join(chunks).decode("utf-8", errors="replace")
    except Exception:
        return None
    finally:
        if sock is not None:
            try:
                sock.close()
            except Exception:
                pass


def activate_verb(verb: str, paths: List[str], query, set_clipboard) -> bool:
    """Sends one action verb for `paths`. For PUBLICLINK, a successful
    `OK\t<url>` reply puts the URL on the clipboard via `set_clipboard`;
    the URL is public by design (never labelled with expiry, FR-006)."""
    reply = query(verb + "\t" + "\t".join(paths))
    if not reply:
        return False
    first = reply.splitlines()[0] if reply.splitlines() else ""
    if verb == "PUBLICLINK":
        if first.startswith("OK\t") and first[3:]:
            set_clipboard(first[3:])
            return True
        return False
    if verb == "DOWNLOAD_COPY":
        # The broker parks the source and answers immediately; the
        # destination is picked inside the app (spec 006, FR-003).
        return first == "PICKER_REQUIRED"
    return first == "OK"


def _set_clipboard(text: str) -> None:
    """Best-effort clipboard write from inside the shell process.

    Tries Gtk first (guarded: importing the wrong Gtk major version into
    the manager process must never crash it), then wl-copy/xclip helpers
    when present. Failure is silent — the menu activation already ran
    server-side and a clipboard miss must not surface as a crash.
    """
    try:
        from gi.repository import Gtk

        clipboard = Gtk.Clipboard.get_default()
        if clipboard is not None:
            clipboard.set_text(text, -1)
            return
    except Exception:
        pass
    try:
        import shutil
        import subprocess

        for tool in ("wl-copy", "xclip"):
            binary = shutil.which(tool)
            if binary:
                args = [binary] if tool == "wl-copy" else [binary, "-selection", "clipboard"]
                subprocess.run(args, input=text.encode("utf-8"), timeout=2, check=False)
                return
    except Exception:
        pass


if FM is not None and GObject is not None:

    class RcloneOverlayExtension(GObject.GObject, FM.InfoProvider):
        def update_file_info(self, file):  # type: ignore[override]
            # Never crash the file manager process.
            apply_update(file, _CACHE)
            return FM.OperationResult.COMPLETE


if FM is not None and GObject is not None and _NAMESPACE_LOADED == "Nautilus":

    class RcloneMenuExtension(GObject.GObject, FM.MenuProvider):
        """Spec 005 lite actions, Nautilus namespace only.

        Nemo/Caja keep the InfoProvider-only behavior: this class is not
        defined under their namespaces, so their menus gain no items.
        """

        def get_file_items(self, files):  # type: ignore[override]
            # Never crash the file manager process; any broker failure
            # means no items (the app-closed behavior of FR-009).
            try:
                paths = []
                for file in files:
                    if file.get_uri_scheme() != "file":
                        continue
                    location = file.get_location()
                    local_path = location.get_path() if location is not None else None
                    if local_path:
                        paths.append(local_path)
                items = []
                for verb, label, sensitive in menu_items_for(paths, broker_query):
                    item = FM.MenuItem(
                        name="RcloneOverlay::" + verb,
                        label=label,
                    )
                    try:
                        item.set_property("sensitive", sensitive)
                    except Exception:
                        pass
                    item.connect("activate", self._on_activate, verb, paths)
                    items.append(item)
                return items
            except Exception:
                return []

        def _on_activate(self, _item, verb, paths):  # noqa: ANN001 - GI callback shape
            try:
                # Activation may do real RC work (refresh/fsinfo/link);
                # the 0.2 s menu-build budget must not apply here.
                activate_verb(
                    verb,
                    paths,
                    lambda line: broker_query(line, timeout=10.0),
                    _set_clipboard,
                )
            except Exception:
                pass
