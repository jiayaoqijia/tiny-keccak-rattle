// Copyright 2026 The tiny-keccak-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What the port's `keccak256` should give, by the Rust crate.

use tiny_keccak::{Hasher, Keccak};

pub fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Keccak::v256();
    hasher.update(data);
    let mut digest = [0u8; 32];
    hasher.finalize(&mut digest);
    digest
}
