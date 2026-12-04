// SPDX-License-Identifier: MIT OR Apache-2.0
//! `signing-station-entropy`: the entropy protection domain.
//!
//! It alone holds the random source - QEMU's virtio-rng - tests and
//! conditions every byte, and seeds the key PD over a ring only the key PD
//! can read. All of it is NoWayOS's library; this program only starts it.

#![no_std]
#![no_main]

use nowayos_entropy_source::EntropyPd;
use sel4_microkit::protection_domain;

#[protection_domain]
fn init() -> EntropyPd {
    nowayos_entropy_source::init()
}
