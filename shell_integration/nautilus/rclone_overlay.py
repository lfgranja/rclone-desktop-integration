# SPDX-License-Identifier: MIT
"""rclone-desktop-integration file-manager overlay (Nautilus/Nemo/Caja).

Thin shell extension: reads the ephemeral projection published by the app
(ADR 0005) and answers O(1) from an in-memory cache. It never queries rclone,
never spawns a process, never reads credentials, and never blocks on network.

Trust boundary: the projection is written by the same user in a 0700 runtime
directory as a 0600 file. It carries display-only badge names; this extension
still validates the snapshot contract (schema, freshness, roots, monotonic
generation) so a stale or forged file cannot paint anything outside managed
roots.
"""

from __future__ import annotations

import json
import os
import time
from typing import Dict, List, Optional

MAX_PROJECTION_BYTES = 4 * 1024 * 1024
SCHEMA_VERSION = 1
KNOWN_BADGES = {"ok", "remote", "partial", "syncing", "error", "unavailable"}
EMBLEM_PREFIX = "rclone-"


def projection_path(runtime_dir: Optional[str] = None) -> Optional[str]:
    runtime = os.environ.get("XDG_RUNTIME_DIR") if runtime_dir is None else runtime_dir
    if not runtime:
        return None
    return os.path.join(runtime, "rclone-desktop-integration", "overlay-projection.json")


def is_inside_roots(path: str, roots: List[str]) -> bool:
    for root in roots:
        trimmed = root[:-1] if root.endswith("/") else root
        if trimmed and (path == trimmed or path.startswith(trimmed + "/")):
            return True
    return False


class ProjectionCache:
    def __init__(self, path: Optional[str] = None) -> None:
        self._path = projection_path() if path is None else path
        self._mtime_ns: Optional[int] = None
        self._size: Optional[int] = None
        self._last_generation: int = 0
        self._generated_at_ms: int = 0
        self._expires_at_ms: int = 0
        self._badges: Dict[str, str] = {}

    def clear(self) -> None:
        self._generated_at_ms = 0
        self._expires_at_ms = 0
        self._badges = {}

    def _reload_if_needed(self, now_ms: Optional[int] = None) -> None:
        if not self._path:
            self.clear()
            return
        try:
            st = os.stat(self._path)
        except OSError:
            self._mtime_ns = None
            self._size = None
            self.clear()
            return
        if st.st_size > MAX_PROJECTION_BYTES:
            self._mtime_ns = st.st_mtime_ns
            self._size = st.st_size
            self.clear()
            return
        if self._mtime_ns == st.st_mtime_ns and self._size == st.st_size:
            return
        self._mtime_ns = st.st_mtime_ns
        self._size = st.st_size
        try:
            with open(self._path, "r", encoding="utf-8") as fh:
                data = json.load(fh)
        except Exception:
            self.clear()
            return
        self._load_data(data, now_ms)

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
            badges[path_value] = badge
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


def _select_namespace() -> Optional[str]:
    # Prefer namespace by install location so the same file can be copied into
    # nautilus-python/nemo-python/caja-python extension dirs.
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
EMBLEM_NAMES = (
    "rclone-ok",
    "rclone-remote",
    "rclone-partial",
    "rclone-syncing",
    "rclone-error",
    "rclone-unavailable",
)


def update_file_info_with_cache(file, cache: ProjectionCache) -> None:
    """Apply/remove rclone emblems based on projection cache.

    Pure logic (no GI types) so it can be unit-tested with fake file objects.
    Any exception is swallowed; callers must never crash the file manager.
    """
    if file.get_uri_scheme() != "file":
        return
    location = file.get_location()
    if location is None:
        return
    local_path = location.get_path()
    if not local_path:
        return
    badge = cache.badge_for(local_path)
    for name in EMBLEM_NAMES:
        delete = getattr(file, "delete_emblem", None)
        if delete is not None:
            try:
                delete(name)
            except Exception:
                pass
    if badge is None:
        return
    add = getattr(file, "add_emblem", None)
    if add is not None:
        add(badge)


if FM is not None and GObject is not None:

    class RcloneOverlayExtension(GObject.GObject, FM.InfoProvider):
        def update_file_info(self, file):  # type: ignore[override]
            try:
                update_file_info_with_cache(file, _CACHE)
            except Exception:
                # Never crash the file manager process.
                pass
            return FM.OperationResult.COMPLETE
