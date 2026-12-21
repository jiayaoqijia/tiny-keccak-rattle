// Copyright 2026 The tiny-keccak-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

mod one {
    pub use tiny_keccak::keccak256;
}

fn main() {
    times::all();
}
