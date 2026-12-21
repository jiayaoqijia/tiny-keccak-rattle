// Copyright 2026 The tiny-keccak-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

// The port's `keccak256`, by the crate's `Keccak::v256()`
mod one {
    use tiny_keccak::{Hasher, Keccak};

    #[inline]
    pub fn keccak256(data: &[u8]) -> [u8; 32] {
        let mut hasher = Keccak::v256();
        hasher.update(data);
        let mut digest = [0u8; 32];
        hasher.finalize(&mut digest);
        digest
    }
}

fn main() {
    times::all();
}
