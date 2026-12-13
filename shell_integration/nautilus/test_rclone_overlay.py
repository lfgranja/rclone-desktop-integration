"""Contract tests for the Nautilus/Nemo/Caja overlay extension (ADR 0005).

Runs without a running file manager. GI namespace checks are skipped when the
namespace is unavailable, but the pure cache/contract tests always run.
"""

from __future__ import annotations

import json
import os
import tempfile
import time
import unittest
import importlib.util
from pathlib import Path


def load_module():
    here = Path(__file__).resolve().parent / "rclone_overlay.py"
    spec = importlib.util.spec_from_file_location("rclone_overlay", here)
    mod = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(mod)
    return mod


MOD = load_module()


class FakeLocation:
    def __init__(self, path):
        self._path = path

    def get_path(self):
        return self._path


class FakeFile:
    def __init__(self, path, scheme="file", location=True):
        self._path = path
        self._scheme = scheme
        self._location = location
        self.added = []
        self.invalidated = 0

    def get_uri_scheme(self):
        return self._scheme

    def get_location(self):
        if not self._location:
            return None
        if self._path is None:
            return FakeLocation(None)
        return FakeLocation(self._path)

    def add_emblem(self, name):
        self.added.append(name)

    def invalidate_extension_info(self):
        self.invalidated += 1
        self.added.clear()


class ProjectionCacheTests(unittest.TestCase):
    def _write(self, data):
        fd, path = tempfile.mkstemp()
        os.write(fd, json.dumps(data).encode())
        os.close(fd)
        self.addCleanup(lambda: os.path.exists(path) and os.remove(path))
        return path

    def test_fresh_snapshot_returns_badge_inside_root(self):
        now = int(time.time() * 1000)
        root = "/mnt/rclone"
        path = self._write(
            {
                "schemaVersion": 1,
                "generatedAtMs": now - 1000,
                "expiresAtMs": now + 5000,
                "generation": 1,
                "roots": [root],
                "entries": [
                    {"path": root + "/a", "badge": "remote", "state": "RemoteOnly", "generation": 1}
                ],
            }
        )
        cache = MOD.ProjectionCache(path)
        self.assertEqual(cache.badge_for(root + "/a", now), "rclone-remote")
        self.assertIsNone(cache.badge_for(root + "/missing", now))

    def test_outside_root_or_unknown_badge_rejected(self):
        now = int(time.time() * 1000)
        root = "/mnt/rclone"
        path = self._write(
            {
                "schemaVersion": 1,
                "generatedAtMs": now - 1000,
                "expiresAtMs": now + 5000,
                "generation": 1,
                "roots": [root],
                "entries": [
                    {"path": "/etc/passwd", "badge": "remote", "state": "RemoteOnly", "generation": 1},
                    {"path": root + "/b", "badge": "bogus", "state": "RemoteOnly", "generation": 1},
                ],
            }
        )
        cache = MOD.ProjectionCache(path)
        self.assertIsNone(cache.badge_for("/etc/passwd", now))
        self.assertIsNone(cache.badge_for(root + "/b", now))

    def test_stale_future_wrong_schema_rejected(self):
        now = int(time.time() * 1000)
        root = "/mnt/rclone"
        for data in [
            {"schemaVersion": 1, "generatedAtMs": now - 5000, "expiresAtMs": now - 1, "generation": 1, "roots": [root], "entries": [{"path": root + "/a", "badge": "ok", "state": "LocalAvailable", "generation": 1}]},
            {"schemaVersion": 1, "generatedAtMs": now + 1000, "expiresAtMs": now + 5000, "generation": 1, "roots": [root], "entries": [{"path": root + "/a", "badge": "ok", "state": "LocalAvailable", "generation": 1}]},
            {"schemaVersion": 2, "generatedAtMs": now - 1000, "expiresAtMs": now + 5000, "generation": 1, "roots": [root], "entries": [{"path": root + "/a", "badge": "ok", "state": "LocalAvailable", "generation": 1}]},
        ]:
            path = self._write(data)
            cache = MOD.ProjectionCache(path)
            self.assertIsNone(cache.badge_for(root + "/a", now))

    def test_generation_regression_clears(self):
        now = int(time.time() * 1000)
        root = "/mnt/rclone"
        path = self._write(
            {"schemaVersion": 1, "generatedAtMs": now - 1000, "expiresAtMs": now + 5000, "generation": 3, "roots": [root], "entries": [{"path": root + "/a", "badge": "remote", "state": "RemoteOnly", "generation": 3}]}
        )
        cache = MOD.ProjectionCache(path)
        self.assertEqual(cache.badge_for(root + "/a", now), "rclone-remote")
        # regress
        with open(path, "w", encoding="utf-8") as fh:
            json.dump({"schemaVersion": 1, "generatedAtMs": now - 1000, "expiresAtMs": now + 5000, "generation": 2, "roots": [root], "entries": [{"path": root + "/a", "badge": "ok", "state": "LocalAvailable", "generation": 2}]}, fh)
        os.utime(path, (time.time() + 2, time.time() + 2))
        self.assertIsNone(cache.badge_for(root + "/a", now + 150))


class UpdateFileInfoContractTests(unittest.TestCase):
    def _cache(self):
        now = int(time.time() * 1000)
        root = "/mnt/rclone"
        fd, path = tempfile.mkstemp()
        os.write(fd, json.dumps({"schemaVersion": 1, "generatedAtMs": now - 1000, "expiresAtMs": now + 5000, "generation": 1, "roots": [root], "entries": [{"path": root + "/a", "badge": "remote", "state": "RemoteOnly", "generation": 1}]}).encode())
        os.close(fd)
        self.addCleanup(lambda: os.path.exists(path) and os.remove(path))
        return MOD.ProjectionCache(path), root

    def test_adds_emblem_for_matching_file_and_clears_others(self):
        cache, root = self._cache()
        painted = MOD.weakref.WeakKeyDictionary()
        f = FakeFile(root + "/a")
        MOD.update_file_info_with_cache(f, cache, painted)
        self.assertEqual(f.added, ["rclone-remote"])

        f2 = FakeFile(root + "/b")
        MOD.update_file_info_with_cache(f2, cache, painted)
        self.assertEqual(f2.added, [])
        self.assertEqual(f2.invalidated, 0)

        # A file we painted that later falls out of the projection is
        # invalidated (the API has no per-emblem removal).
        now = int(time.time() * 1000)
        fd, empty_path = tempfile.mkstemp()
        os.write(
            fd,
            json.dumps(
                {
                    "schemaVersion": 1,
                    "generatedAtMs": now - 1000,
                    "expiresAtMs": now + 5000,
                    "generation": 2,
                    "roots": [root],
                    "entries": [],
                }
            ).encode(),
        )
        os.close(fd)
        self.addCleanup(lambda: os.path.exists(empty_path) and os.remove(empty_path))
        empty_cache = MOD.ProjectionCache(empty_path)
        MOD.update_file_info_with_cache(f, empty_cache, painted)
        self.assertEqual(f.added, [])
        self.assertEqual(f.invalidated, 1)

    def test_nautilus_namespace_paints_like_the_other_managers(self):
        # Cycle 094: with sized PNG icons installed, Nautilus draws the
        # emblems (assess 093); the extension no longer suppresses them.
        cache, root = self._cache()
        painted = MOD.weakref.WeakKeyDictionary()
        f = FakeFile(root + "/a")
        MOD.update_file_info_with_cache(f, cache, painted)
        self.assertEqual(f.added, ["rclone-remote"])
        self.assertEqual(f.invalidated, 0)
        self.assertEqual(list(painted), [f])

    def test_nemo_and_caja_namespaces_still_paint(self):
        cache, root = self._cache()
        for namespace in ("Nemo", "Caja"):
            painted = MOD.weakref.WeakKeyDictionary()
            f = FakeFile(root + "/a")
            MOD.update_file_info_with_cache(f, cache, painted)
            self.assertEqual(f.added, ["rclone-remote"], namespace)

    def test_non_file_scheme_or_missing_location_is_noop(self):
        cache, root = self._cache()
        f = FakeFile(root + "/a", scheme="smb")
        MOD.update_file_info_with_cache(f, cache)
        self.assertEqual(f.added, [])
        self.assertEqual(f.invalidated, 0)

        f2 = FakeFile(None, location=False)
        MOD.update_file_info_with_cache(f2, cache)
        self.assertEqual(f2.added, [])
        self.assertEqual(f2.invalidated, 0)

    def test_wrapper_swallows_errors_and_missing_invalidate_api(self):
        cache, root = self._cache()

        class Weird(FakeFile):
            def add_emblem(self, name):
                raise RuntimeError("boom")

        weirds = Weird(root + "/a")
        self.assertFalse(MOD.apply_update(weirds, cache))  # reports failure, never raises

        class NoApi(FakeFile):
            invalidate_extension_info = None

        f2 = NoApi(root + "/a")
        MOD.update_file_info_with_cache(f2, cache, MOD.weakref.WeakKeyDictionary())
        self.assertEqual(f2.added, ["rclone-remote"])


class NamespaceAvailabilityTests(unittest.TestCase):
    def _resolve(self, namespace, versions):
        try:
            import gi
        except Exception as e:  # pragma: no cover - host without PyGObject
            self.skipTest(f"PyGObject unavailable: {e}")
        for version in versions:
            try:
                gi.require_version(namespace, version)
                mod = __import__("gi.repository." + namespace, fromlist=[namespace])
                return getattr(mod, namespace, mod)
            except Exception:  # pragma: no cover - version probing
                continue
        self.skipTest(f"{namespace} typelib not available on this host")

    def _check(self, namespace, versions):
        # Import/version probing may skip on hosts without the typelib; the
        # contract assertions below run outside that try so a regression to a
        # namespace that lost `add_emblem` fails the gate instead of skipping.
        fm = self._resolve(namespace, versions)
        self.assertTrue(hasattr(fm, "InfoProvider"))
        self.assertTrue(hasattr(fm.InfoProvider, "update_file_info"))
        self.assertTrue(hasattr(fm.FileInfo, "add_emblem"))
        self.assertTrue(hasattr(fm.FileInfo, "invalidate_extension_info"))
        self.assertTrue(hasattr(fm.FileInfo, "get_uri_scheme"))
        self.assertTrue(hasattr(fm, "OperationResult"))

    def test_nautilus_41_namespace_contract(self):
        self._check("Nautilus", ["4.1", "4.0"])

    def test_nemo_30_namespace_contract(self):
        self._check("Nemo", ["3.0"])


class NamespaceSelectionTests(unittest.TestCase):
    def test_comm_maps_to_namespace(self):
        self.assertEqual(MOD.namespace_from_comm("nautilus\n"), "Nautilus")
        self.assertEqual(MOD.namespace_from_comm("nemo"), "Nemo")
        self.assertEqual(MOD.namespace_from_comm("caja"), "Caja")
        self.assertEqual(MOD.namespace_from_comm("nemo-desktop"), "Nemo")
        self.assertIsNone(MOD.namespace_from_comm("bash"))

    def test_projection_path_requires_runtime_dir(self):
        self.assertIsNone(MOD.projection_path(runtime_dir=""))
        self.assertTrue(
            MOD.projection_path(runtime_dir="/run/user/1000").endswith(
                "rclone-desktop-integration/overlay-projection.json"
            )
        )


class ProjectionHardeningTests(unittest.TestCase):
    def _write(self, data, *, raw=None):
        fd, path = tempfile.mkstemp()
        os.write(fd, raw if raw is not None else json.dumps(data).encode())
        os.close(fd)
        self.addCleanup(lambda: os.path.exists(path) and os.remove(path))
        return path

    def test_oversized_and_invalid_json_clear_cache(self):
        now = int(time.time() * 1000)
        root = "/mnt/rclone"
        good = {
            "schemaVersion": 1,
            "generatedAtMs": now - 1000,
            "expiresAtMs": now + 5000,
            "generation": 1,
            "roots": [root],
            "entries": [{"path": root + "/a", "badge": "remote", "state": "RemoteOnly", "generation": 1}],
        }
        huge = self._write(None, raw=b"{" + b" " * (MOD.MAX_PROJECTION_BYTES + 1) + b"}")
        cache = MOD.ProjectionCache(huge)
        self.assertIsNone(cache.badge_for(root + "/a", now))

        invalid = self._write(None, raw=b"not json")
        cache = MOD.ProjectionCache(invalid)
        self.assertIsNone(cache.badge_for(root + "/a", now))

        array = self._write([1, 2, 3])
        cache = MOD.ProjectionCache(array)
        self.assertIsNone(cache.badge_for(root + "/a", now))

        self.assertIsNotNone(MOD.ProjectionCache(self._write(good)).badge_for(root + "/a", now))

    def test_loaded_cache_expires_without_file_change(self):
        now = int(time.time() * 1000)
        root = "/mnt/rclone"
        path = self._write(
            {
                "schemaVersion": 1,
                "generatedAtMs": now - 1000,
                "expiresAtMs": now + 1000,
                "generation": 1,
                "roots": [root],
                "entries": [{"path": root + "/a", "badge": "remote", "state": "RemoteOnly", "generation": 1}],
            }
        )
        cache = MOD.ProjectionCache(path)
        self.assertEqual(cache.badge_for(root + "/a", now), "rclone-remote")
        self.assertIsNone(cache.badge_for(root + "/a", now + 2000))

    def test_backward_clock_step_does_not_freeze_stats(self):
        now = int(time.time() * 1000)
        root = "/mnt/rclone"
        path = self._write(
            {
                "schemaVersion": 1,
                "generatedAtMs": now - 1000,
                "expiresAtMs": now + 5000,
                "generation": 1,
                "roots": [root],
                "entries": [{"path": root + "/a", "badge": "remote", "state": "RemoteOnly", "generation": 1}],
            }
        )
        cache = MOD.ProjectionCache(path)
        self.assertEqual(cache.badge_for(root + "/a", now), "rclone-remote")

        # The wall clock steps back an hour; a publisher snapshot valid in the
        # new timeline must be read on the next call, not frozen for an hour.
        back = now - 3_600_000
        with open(path, "w", encoding="utf-8") as fh:
            json.dump(
                {
                    "schemaVersion": 1,
                    "generatedAtMs": back - 1000,
                    "expiresAtMs": back + 5000,
                    "generation": 2,
                    "roots": [root],
                    "entries": [{"path": root + "/a", "badge": "ok", "state": "LocalAvailable", "generation": 2}],
                },
                fh,
            )
        os.utime(path, (time.time() + 1, time.time() + 1))
        self.assertEqual(cache.badge_for(root + "/a", back + 1000), "rclone-ok")

    def test_stat_is_throttled_and_ttl_still_applies(self):
        now = int(time.time() * 1000)
        root = "/mnt/rclone"
        path = self._write(
            {
                "schemaVersion": 1,
                "generatedAtMs": now - 1000,
                "expiresAtMs": now + 1000,
                "generation": 1,
                "roots": [root],
                "entries": [{"path": root + "/a", "badge": "remote", "state": "RemoteOnly", "generation": 1}],
            }
        )
        cache = MOD.ProjectionCache(path)
        calls = {"n": 0}
        real_open = MOD.os.open

        def counting_open(*args, **kwargs):
            calls["n"] += 1
            return real_open(*args, **kwargs)

        MOD.os.open = counting_open
        try:
            self.assertEqual(cache.badge_for(root + "/a", now), "rclone-remote")
            self.assertEqual(calls["n"], 1)

            # A new snapshot inside the 100 ms window is not read yet...
            with open(path, "w", encoding="utf-8") as fh:
                json.dump(
                    {
                        "schemaVersion": 1,
                        "generatedAtMs": now - 1000,
                        "expiresAtMs": now + 1000,
                        "generation": 2,
                        "roots": [root],
                        "entries": [{"path": root + "/a", "badge": "ok", "state": "LocalAvailable", "generation": 2}],
                    },
                    fh,
                )
            os.utime(path, (time.time() + 1, time.time() + 1))
            self.assertEqual(cache.badge_for(root + "/a", now + 50), "rclone-remote")
            self.assertEqual(calls["n"], 1)

            # ...and is picked up after the window.
            self.assertEqual(cache.badge_for(root + "/a", now + 150), "rclone-ok")
            self.assertEqual(calls["n"], 2)

            # The TTL check does not depend on the stat throttle.
            self.assertIsNone(cache.badge_for(root + "/a", now + 2000))
            self.assertEqual(calls["n"], 3)
        finally:
            MOD.os.open = real_open

    def test_badge_swap_invalidates_before_adding_the_new_one(self):
        now = int(time.time() * 1000)
        root = "/mnt/rclone"
        path = self._write(
            {
                "schemaVersion": 1,
                "generatedAtMs": now - 1000,
                "expiresAtMs": now + 5000,
                "generation": 1,
                "roots": [root],
                "entries": [{"path": root + "/a", "badge": "remote", "state": "RemoteOnly", "generation": 1}],
            }
        )
        cache = MOD.ProjectionCache(path)
        painted = MOD.weakref.WeakKeyDictionary()
        f = FakeFile(root + "/a")
        MOD.update_file_info_with_cache(f, cache, painted)
        self.assertEqual(f.added, ["rclone-remote"])

        with open(path, "w", encoding="utf-8") as fh:
            json.dump(
                {
                    "schemaVersion": 1,
                    "generatedAtMs": now - 1000,
                    "expiresAtMs": now + 5000,
                    "generation": 2,
                    "roots": [root],
                    "entries": [{"path": root + "/a", "badge": "ok", "state": "LocalAvailable", "generation": 2}],
                },
                fh,
            )
        os.utime(path, (time.time() + 1, time.time() + 1))
        MOD.update_file_info_with_cache(f, cache, painted, now + 150)
        self.assertEqual(f.invalidated, 1)
        self.assertEqual(f.added, ["rclone-ok"])

    def test_fifo_at_projection_path_does_not_block(self):
        root = "/mnt/rclone"
        directory = tempfile.mkdtemp()
        fifo = os.path.join(directory, "overlay-projection.json")
        os.mkfifo(fifo)
        self.addCleanup(lambda: os.path.exists(fifo) and os.remove(fifo))
        cache = MOD.ProjectionCache(fifo)
        started = time.time()
        self.assertIsNone(cache.badge_for(root + "/a", int(time.time() * 1000)))
        self.assertLess(time.time() - started, 1.0)

    def test_generation_recovery_and_path_normalization(self):
        now = int(time.time() * 1000)
        root = "/mnt/rclone/"
        path = self._write(
            {
                "schemaVersion": 1,
                "generatedAtMs": now - 1000,
                "expiresAtMs": now + 5000,
                "generation": 2,
                "roots": [root],
                "entries": [
                    {"path": "/mnt/rclone/a/../b", "badge": "ok", "state": "LocalAvailable", "generation": 2}
                ],
            }
        )
        cache = MOD.ProjectionCache(path)
        # Trailing-slash root and `..` segment normalize to the managed path.
        self.assertEqual(cache.badge_for("/mnt/rclone/b", now), "rclone-ok")
        # A regression clears, then a higher generation recovers.
        with open(path, "w", encoding="utf-8") as fh:
            json.dump(
                {
                    "schemaVersion": 1,
                    "generatedAtMs": now - 1000,
                    "expiresAtMs": now + 5000,
                    "generation": 1,
                    "roots": ["/mnt/rclone"],
                    "entries": [{"path": "/mnt/rclone/b", "badge": "ok", "state": "LocalAvailable", "generation": 1}],
                },
                fh,
            )
        os.utime(path, (time.time() + 1, time.time() + 1))
        self.assertIsNone(cache.badge_for("/mnt/rclone/b", now + 150))
        with open(path, "w", encoding="utf-8") as fh:
            json.dump(
                {
                    "schemaVersion": 1,
                    "generatedAtMs": now - 1000,
                    "expiresAtMs": now + 5000,
                    "generation": 3,
                    "roots": ["/mnt/rclone"],
                    "entries": [{"path": "/mnt/rclone/b", "badge": "remote", "state": "RemoteOnly", "generation": 3}],
                },
                fh,
            )
        os.utime(path, (time.time() + 2, time.time() + 2))
        self.assertEqual(cache.badge_for("/mnt/rclone/b", now + 300), "rclone-remote")


class BrokerMenuTests(unittest.TestCase):
    """Spec 005 pure menu/broker logic, exercised without a GI shell."""

    def test_parse_menu_reply_keeps_valid_lines_and_ignores_garbage(self):
        reply = (
            "ITEM\tREFRESH\tenabled\n"
            "garbage line\n"
            "ITEM\tPUBLICLINK\tdisabled\n"
            "ITEM\tBOGUS\tenabled\n"
            "ITEM\tREFRESH\tmaybe\n"
        )
        self.assertEqual(
            MOD.parse_menu_reply(reply),
            [
                ("REFRESH", "Atualizar listagem", True),
                ("PUBLICLINK", "Copiar link público", False),
            ],
        )

    def test_menu_items_for_empty_selection_never_queries(self):
        calls = []

        def query(line):
            calls.append(line)
            return "ITEM\tREFRESH\tenabled\n"

        self.assertEqual(MOD.menu_items_for([], query), [])
        self.assertEqual(calls, [])

    def test_menu_items_for_sends_paths_and_maps_sensitivity(self):
        seen = []

        def query(line):
            seen.append(line)
            return "ITEM\tREFRESH\tenabled\nITEM\tPUBLICLINK\tdisabled\n"

        items = MOD.menu_items_for(["/mnt/rclone/a.txt"], query)
        self.assertEqual(seen, ["MENU_ITEMS\t/mnt/rclone/a.txt"])
        self.assertEqual(
            items,
            [
                ("REFRESH", "Atualizar listagem", True),
                ("PUBLICLINK", "Copiar link público", False),
            ],
        )

    def test_menu_items_for_broker_failure_means_no_items(self):
        self.assertEqual(MOD.menu_items_for(["/mnt/rclone/a.txt"], lambda _line: None), [])

    def test_activate_public_link_copies_url_without_expiry_text(self):
        copied = []
        ok = MOD.activate_verb(
            "PUBLICLINK",
            ["/mnt/rclone/a.txt"],
            lambda _line: "OK\t https://example.invalid/x\n".replace("OK\t ", "OK\t"),
            copied.append,
        )
        self.assertTrue(ok)
        self.assertEqual(copied, ["https://example.invalid/x"])
        self.assertNotIn("expir", copied[0])

    def test_menu_items_for_includes_download_copy_when_enabled(self):
        def query(_line):
            return (
                "ITEM\tREFRESH\tenabled\n"
                "ITEM\tPUBLICLINK\tenabled\n"
                "ITEM\tDOWNLOAD_COPY\tenabled\n"
            )

        items = MOD.menu_items_for(["/mnt/rclone/a.txt"], query)
        self.assertEqual(
            items,
            [
                ("REFRESH", "Atualizar listagem", True),
                ("PUBLICLINK", "Copiar link público", True),
                ("DOWNLOAD_COPY", "Baixar cópia para…", True),
            ],
        )

    def test_activate_download_copy_expects_picker_required(self):
        seen = []

        def query(line):
            seen.append(line)
            return "PICKER_REQUIRED\n"

        self.assertTrue(
            MOD.activate_verb("DOWNLOAD_COPY", ["/mnt/rclone/a.txt"], query, lambda _t: None)
        )
        self.assertEqual(seen, ["DOWNLOAD_COPY\t/mnt/rclone/a.txt"])
        self.assertFalse(
            MOD.activate_verb(
                "DOWNLOAD_COPY", ["/mnt/rclone/a.txt"], lambda _l: "OK\n", lambda _t: None
            )
        )

    def test_activate_refresh_ok_and_error_paths(self):
        self.assertTrue(
            MOD.activate_verb("REFRESH", ["/mnt/rclone/a.txt"], lambda _l: "OK\n", lambda _t: None)
        )
        self.assertFalse(
            MOD.activate_verb(
                "REFRESH", ["/mnt/rclone/a.txt"], lambda _l: "ERR\tunavailable\n", lambda _t: None
            )
        )

    def test_broker_query_round_trips_over_unix_socket(self):
        import socket
        import threading

        tmp = tempfile.mkdtemp()
        path = os.path.join(tmp, "broker.sock")
        received = []

        def serve():
            server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            server.bind(path)
            server.listen(1)
            conn, _ = server.accept()
            received.append(conn.recv(4096).decode("utf-8"))
            conn.sendall(b"ITEM\tREFRESH\tenabled\n")
            conn.close()
            server.close()

        thread = threading.Thread(target=serve, daemon=True)
        thread.start()
        for _ in range(100):
            if os.path.exists(path):
                break
            time.sleep(0.02)
        reply = MOD.broker_query("MENU_ITEMS\t/mnt/rclone/a.txt", socket_path=path, timeout=2.0)
        thread.join(timeout=2)
        self.assertEqual(reply, "ITEM\tREFRESH\tenabled\n")
        self.assertEqual(received, ["MENU_ITEMS\t/mnt/rclone/a.txt\n"])

    def test_broker_query_absent_socket_returns_none(self):
        self.assertIsNone(
            MOD.broker_query("MENU_ITEMS\t/x", socket_path="/nonexistent/broker.sock", timeout=0.2)
        )

    def test_set_clipboard_never_raises_without_helpers(self):
        # With no Gtk clipboard and no wl-copy/xclip on PATH, the helper
        # must degrade silently instead of crashing the shell process.
        import unittest.mock as mock

        with mock.patch("shutil.which", return_value=None):
            MOD._set_clipboard("https://example.invalid/x")

    def test_broker_socket_path_uses_runtime_dir(self):
        self.assertEqual(
            MOD.broker_socket_path("/run/user/1000"),
            "/run/user/1000/rclone-desktop-integration/broker.sock",
        )



class PayloadHygieneTest(unittest.TestCase):
    """Hygiene greps for the shipped shell payloads (spec 006, SC-003/SC-006).

    The plugins are same-UID hint renderers over a Unix socket: they must
    never carry credential or RC-endpoint literals, and no surface may
    offer pause/resume or validity wording. The bare expiry word is not
    banned (projection TTL fields such as `expiresAtMs` are legitimate);
    the PT validity phrasings are banned instead, and the rendered
    frontend surface is pinned separately.
    """

    PAYLOADS = (
        Path(__file__).resolve().parent / "rclone_overlay.py",
        Path(__file__).resolve().parent.parent / "dolphin" / "rcloneactionplugin.cpp",
        Path(__file__).resolve().parent.parent / "dolphin" / "rcloneoverlayplugin.cpp",
    )

    def _payload_text(self) -> str:
        return "\n".join(path.read_text(encoding="utf-8") for path in self.PAYLOADS)

    def test_payloads_carry_no_credential_or_endpoint_literals(self):
        lowered = self._payload_text().lower()
        for forbidden in (
            "password",
            "authorization",
            "bearer",
            "token",
            "secret",
            "5572",
            "127.0.0.1",
            "http://",
            "https://",
        ):
            self.assertNotIn(forbidden, lowered)

    def test_payloads_carry_no_pause_or_resume_wording(self):
        lowered = self._payload_text().lower()
        for forbidden in (
            "pausar",
            "pausa",
            "pausing",
            "suspender",
            "retomar",
            "resume",
            "pause",
            # Validity labelling (FR-009) in the shell surfaces: the natural
            # PT wording must not slip past just because "expiry" is a
            # legitimate projection-TTL concept elsewhere in these files.
            "validade",
            "válido",
            "válida",
            "expira ",
        ):
            self.assertNotIn(forbidden, lowered)

if __name__ == "__main__":
    unittest.main()
