#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Tests of tools/check-no-network: a station with nothing that could reach
a network passes, and each way of adding one fails, named. `make no-network`
runs them before the check itself. Python standard library only."""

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
    """tools/check-no-network as a module (it has no .py ending)."""
    path = os.path.join(HERE, "check-no-network")
    loader = importlib.machinery.SourceFileLoader("check_no_network", path)
    spec = importlib.util.spec_from_loader(loader.name, loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


TOOL = load()

GRANTS = """\
# A comment naming the network role changes nothing: role x network
system demo
role virtio_input input
role display display
role entropy entropy
role key security
role ui ui
device display fw_cfg rw
device virtio_input virtio_mmio_24_31 rw
device entropy rng rw
map ui framebuffer rw
"""

QEMU = """\
# No -netdev here: a comment is not an option.
-global virtio-mmio.force-legacy=false
-device virtio-keyboard-device
-device virtio-tablet-device
-device ramfb
-object rng-random,id=rng0,filename=/dev/urandom
-device virtio-rng-device,rng=rng0,bus=virtio-mmio-bus.8
"""

LOCK = """\
version = 4

[[package]]
name = "nowayos-ui"
version = "0.1.0"

[[package]]
name = "nowayos-key"
version = "0.1.0"
"""


def station(tmp, grants=GRANTS, qemu=QEMU, lock=LOCK, pds_lock=LOCK, with_grants=True):
    """A station's app folder in `tmp`, with these files."""
    os.makedirs(os.path.join(tmp, "systems"))
    os.makedirs(os.path.join(tmp, "pds"))
    files = {"systems/station.system": "<system />\n", "systems/station.qemu": qemu,
             "Cargo.lock": lock, "pds/Cargo.lock": pds_lock}
    if with_grants:
        files["systems/station.grants"] = grants
    for name, text in files.items():
        with open(os.path.join(tmp, name), "w", encoding="utf-8") as handle:
            handle.write(text)
    return tmp


def run(**files):
    """(exit status, stdout, stderr) of the check on a station with `files`."""
    with tempfile.TemporaryDirectory() as tmp:
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            status = TOOL.main(["--app", station(tmp, **files)])
        return status, out.getvalue(), err.getvalue()


def package(name):
    return f'\n[[package]]\nname = "{name}"\nversion = "1.0.0"\n'


class CheckNoNetwork(unittest.TestCase):
    def assert_fails(self, result, reason):
        status, _, err = result
        self.assertEqual(status, 1, err)
        self.assertIn(reason, err)

    def test_a_station_with_no_network_passes(self):
        status, out, err = run()
        self.assertEqual(status, 0, err)
        self.assertIn("no-network: PASS - 1 system(s)", out)

    def test_a_network_pd_fails(self):
        self.assert_fails(run(grants=GRANTS + "role net_stack network\n"),
                          "protection domain 'net_stack' has the role 'network'")

    def test_a_device_the_station_does_not_list_fails(self):
        for device in ("virtio_mmio_0_7", "gem", "eth0", "usb_xhci"):
            self.assert_fails(run(grants=GRANTS + f"device nic {device} rw\n"),
                              f"protection domain 'nic' holds the device {device!r}, which is not one the "
                              f"station lists")

    def test_every_device_the_station_lists_has_its_reason(self):
        for device, reason in TOOL.DEVICES.items():
            self.assertTrue(reason.strip(), device)

    def test_a_network_device_in_qemu_fails(self):
        for line, reason in (
            ("-device virtio-net-device,netdev=n0", "-device virtio-net-device is a network card"),
            ("-device e1000", "-device e1000 is a network card"),
            ("-device usb-net", "-device usb-net is a network card"),
            ("-netdev user,id=n0", "-netdev gives QEMU a network"),
            ("-nic user", "-nic gives QEMU a network"),
            ("-net nic", "-net gives QEMU a network"),
            ("-netdev=user", "-netdev=user gives QEMU a network"),
        ):
            self.assert_fails(run(qemu=QEMU + line + "\n"), reason)

    def test_a_network_stack_or_driver_crate_fails_in_either_lock(self):
        for name in ("smoltcp", "nowayos-ip", "nowayos-net-stack", "nowayos-net-client", "nowayos-virtio-net",
                     "nowayos-gem-net", "nowayos-socket", "nowayos-tls-crypto", "embassy-net",
                     "nowayos-network-anything", "nowayos-gemini"):
            self.assert_fails(run(pds_lock=LOCK + package(name)),
                              f"the crate {name!r} is a network stack or driver")
            self.assert_fails(run(lock=LOCK + package(name)), f"the crate {name!r} is a network stack or driver")

    def test_the_two_library_crates_and_other_crates_pass(self):
        for name in ("nowayos-gem", "nowayos-net", "nowayos-entropy", "nowayos-key", "network-free",
                     "generic-array"):
            status, _, err = run(pds_lock=LOCK + package(name))
            self.assertEqual(status, 0, err)

    def test_each_library_crate_has_its_reason_and_would_fail_without_it(self):
        for name, reason in TOOL.LIBRARY.items():
            self.assertTrue(reason.strip(), name)
            self.assertTrue(name in TOOL.CRATES or name.startswith(TOOL.CRATE_PREFIXES), name)

    def test_a_boards_own_variant_is_checked_too(self):
        with tempfile.TemporaryDirectory() as tmp:
            app = station(tmp)
            board = os.path.join(app, "systems", "rpi5b_2gb")
            os.makedirs(board)
            for name, text in (("station.system", "<system />\n"),
                               ("station.grants", GRANTS + "device nic gem rw\n")):
                with open(os.path.join(board, name), "w", encoding="utf-8") as handle:
                    handle.write(text)
            err = io.StringIO()
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
                status = TOOL.main(["--app", app])
            self.assertEqual(status, 1, err.getvalue())
            self.assertIn("rpi5b_2gb/station.grants", err.getvalue())
            self.assertIn("holds the device 'gem'", err.getvalue())

    def test_a_system_with_no_grants_file_fails(self):
        self.assert_fails(run(with_grants=False), "no station.grants beside it")

    def test_every_problem_is_reported(self):
        status, _, err = run(grants=GRANTS + "role net_stack network\ndevice nic gem rw\n",
                             qemu=QEMU + "-device virtio-net-device\n", pds_lock=LOCK + package("smoltcp"))
        self.assertEqual(status, 1, err)
        self.assertEqual(len([line for line in err.splitlines() if line.startswith("    ")]), 4, err)

    def test_what_cannot_be_read_is_an_error_not_a_pass(self):
        status, _, err = run(pds_lock="not a lock file [")
        self.assertEqual(status, 2, err)
        status, _, err = run(pds_lock="version = 4\n")
        self.assertEqual(status, 2, err)
        with tempfile.TemporaryDirectory() as tmp:
            err = io.StringIO()
            with contextlib.redirect_stderr(err):
                self.assertEqual(TOOL.main(["--app", tmp]), 2)


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    unittest.main(verbosity=0)
