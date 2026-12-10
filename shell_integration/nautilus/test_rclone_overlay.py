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
        self.deleted = []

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

    def delete_emblem(self, name):
        self.deleted.append(name)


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
        self.assertIsNone(cache.badge_for(root + "/a", now))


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
        f = FakeFile(root + "/a")
        MOD.update_file_info_with_cache(f, cache)
        self.assertEqual(f.added, ["rclone-remote"])
        self.assertEqual(set(f.deleted), set(MOD.EMBLEM_NAMES))

        f2 = FakeFile(root + "/b")
        MOD.update_file_info_with_cache(f2, cache)
        self.assertEqual(f2.added, [])
        self.assertEqual(set(f2.deleted), set(MOD.EMBLEM_NAMES))

    def test_non_file_scheme_or_missing_location_is_noop(self):
        cache, root = self._cache()
        f = FakeFile(root + "/a", scheme="smb")
        MOD.update_file_info_with_cache(f, cache)
        self.assertEqual(f.added, [])
        self.assertEqual(f.deleted, [])

        f2 = FakeFile(None, location=False)
        MOD.update_file_info_with_cache(f2, cache)
        self.assertEqual(f2.added, [])
        self.assertEqual(f2.deleted, [])

    def test_delete_emblem_exception_does_not_crash(self):
        cache, root = self._cache()

        class Weird(FakeFile):
            def delete_emblem(self, name):
                raise RuntimeError("boom")

        f = Weird(root + "/a")
        MOD.update_file_info_with_cache(f, cache)  # must not raise
        self.assertEqual(f.added, ["rclone-remote"])


class NamespaceAvailabilityTests(unittest.TestCase):
    def _check(self, namespace, versions):
        try:
            import gi
        except Exception as e:
            self.skipTest(f"PyGObject unavailable: {e}")
        for version in versions:
            try:
                gi.require_version(namespace, version)
                mod = __import__("gi.repository." + namespace, fromlist=[namespace])
                fm = getattr(mod, namespace, mod)
                self.assertTrue(hasattr(fm, "InfoProvider"))
                self.assertTrue(hasattr(fm.FileInfo, "add_emblem"))
                return
            except Exception:
                continue
        self.skipTest(f"{namespace} typelib not available on this host")

    def test_nautilus_41_namespace_contract(self):
        self._check("Nautilus", ["4.1", "4.0"])

    def test_nemo_30_namespace_contract(self):
        self._check("Nemo", ["3.0"])


if __name__ == "__main__":
    unittest.main()
