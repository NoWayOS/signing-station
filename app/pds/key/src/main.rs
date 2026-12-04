// SPDX-License-Identifier: MIT OR Apache-2.0
//! `signing-station-key`: the key protection domain.
//!
//! The PD is NoWayOS's library (`nowayos-key`): it keys its own generator
//! from one seed off the entropy PD's ring, makes the station's keys, keeps
//! them in the key region - memory the system maps into this PD and no
//! other - and signs, for the clients named here, bytes it reads and hashes
//! itself. This program says only what the station's system gives it.
//!
//! Today that is one key and **no client**: nothing in the station can ask
//! for a signature yet. A client is a line in [`CONFIG`], and a channel and
//! a region in `systems/signing-station.system`: adding one is a change to
//! both, in plain sight.

#![no_std]
#![no_main]

use nowayos_key::{Config, KeyPd};
use sel4_microkit::protection_domain;

/// What `systems/signing-station.system` gives the key PD: the entropy PD
/// on channel 0, its seed ring in read-write and read-only regions 0, one
/// key to make, and no client.
static CONFIG: Config = Config {
    entropy: 0,
    seed_control: 0,
    seed_messages: 0,
    keys: 1,
    clients: &[],
};

#[protection_domain]
fn init() -> KeyPd {
    nowayos_key::init(&CONFIG)
}
