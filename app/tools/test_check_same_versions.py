#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Tests of tools/check-same-versions: the station's locks may hold a crate
NoWayOS's also hold only at a version NoWayOS has. `make same-versions` runs
them before the check itself. Python standard library only."""

import contextlib
import importlib.machinery
import importlib.util
import io
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))


def load():
    path = os.path.join(HERE, "check-same-versions")
    loader = importlib.machinery.SourceFileLoader("check_same_versions", path)
    spec = importlib.util.spec_from_loader(loader.name, loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


TOOL = load()
SOURCE = 'source = "registry+https://github.com/rust-lang/crates.io-index"\n'


def lock(*packages):
    """A Cargo.lock naming (name, version, third-party?) packages."""
    text = "version = 4\n"
    for name, version, third_party in packages:
        text += f'\n[[package]]\nname = "{name}"\nversion = "{version}"\n' + (SOURCE if third_party else "")
    return text


OURS = ("nowayos-ui", "0.1.0", False)


def run(app_lock, pds_lock, nowayos_lock, nowayos_pds_lock):
    """(exit status, stdout, stderr) of the check on these four locks."""
    with tempfile.TemporaryDirectory() as tmp:
        for folder, root, pds in (("app", app_lock, pds_lock), ("nowayos", nowayos_lock, nowayos_pds_lock)):
            os.makedirs(os.path.join(tmp, folder, "pds"))
            for name, text in (("Cargo.lock", root), (os.path.join("pds", "Cargo.lock"), pds)):
                with open(os.path.join(tmp, folder, name), "w", encoding="utf-8") as handle:
                    handle.write(text)
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            status = TOOL.main(["--app", os.path.join(tmp, "app")])
        return status, out.getvalue(), err.getvalue()


class CheckSameVersions(unittest.TestCase):
    def test_the_same_versions_pass(self):
        same = lock(OURS, ("sha2", "0.11.0", True))
        status, out, err = run(same, same, same, same)
        self.assertEqual(status, 0, err)
        self.assertIn("same-versions: PASS", out)

    def test_a_newer_release_than_nowayos_has_fails_with_the_command(self):
        theirs = lock(OURS, ("sha2", "0.11.0", True))
        mine = lock(OURS, ("sha2", "0.11.1", True))
        status, _, err = run(theirs, mine, theirs, theirs)
        self.assertEqual(status, 1, err)
        self.assertIn("pds/Cargo.lock: sha2 0.11.1, but NoWayOS's pds/Cargo.lock has 0.11.0", err)
        self.assertIn("in pds/: cargo update -p sha2@0.11.1 --precise 0.11.0", err)
        status, _, err = run(mine, theirs, theirs, theirs)
        self.assertEqual(status, 1, err)
        self.assertIn("in app/: cargo update -p sha2@0.11.1 --precise 0.11.0", err)

    def test_any_of_nowayos_versions_of_a_crate_passes(self):
        theirs = lock(("sha2", "0.10.9", True), ("sha2", "0.11.0", True))
        for version in ("0.10.9", "0.11.0"):
            status, _, err = run(lock(("sha2", version, True)), theirs, theirs, theirs)
            self.assertEqual(status, 0, err)

    def test_a_crate_nowayos_does_not_have_is_the_stations_own(self):
        theirs = lock(OURS, ("sha2", "0.11.0", True))
        mine = lock(OURS, ("sha2", "0.11.0", True), ("qr-reader", "9.9.9", True))
        status, _, err = run(mine, theirs, theirs, theirs)
        self.assertEqual(status, 0, err)

    def test_our_own_crates_are_not_compared(self):
        theirs = lock(("nowayos-ui", "0.1.0", False))
        mine = lock(("nowayos-ui", "0.2.0", False), ("signing-station-app", "0.1.0", False))
        status, _, err = run(mine, mine, theirs, theirs)
        self.assertEqual(status, 0, err)

    def test_a_lock_that_cannot_be_read_is_an_error_not_a_pass(self):
        good = lock(OURS)
        status, _, err = run(good, "not a lock [", good, good)
        self.assertEqual(status, 2, err)
        status, _, err = run(good, good, "version = 4\n", good)
        self.assertEqual(status, 2, err)


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    unittest.main(verbosity=0)
