// Copyright 2026 The tiny-keccak-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the hash functions. This file also compiles against the Rust crate `tiny-keccak`, with which it compares: see
// README.md.

use crate::one::keccak256;
use std::hint::black_box;
use std::time::Instant;
use tiny_keccak::{keccakf, Hasher, Keccak, Kmac, ParallelHash, Sha3, Shake, TupleHash, Xof};

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<40} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 15 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..15 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let data = black_box(vec![7u8; 1 << 20]);

    // The sizes that hashing a trie uses most: a key, two words, a block of the rate, and a large node
    println!("keccak256");
    for (name, len, rounds) in [
        ("  32 bytes", 32, 100_000),
        ("  64 bytes", 64, 100_000),
        ("  136 bytes", 136, 50_000),
        ("  1024 bytes", 1024, 10_000),
    ] {
        time!(name, rounds, {
            black_box(keccak256(black_box(&data[..len])));
        });
    }
    println!("Keccak::v256, update and finalize");
    for (name, len, rounds) in [
        ("  32 bytes", 32, 100_000),
        ("  64 bytes", 64, 100_000),
        ("  136 bytes", 136, 50_000),
        ("  1024 bytes", 1024, 10_000),
        ("  4096 bytes", 4096, 5_000),
        ("  1048576 bytes", 1 << 20, 20),
    ] {
        time!(name, rounds, {
            let mut hasher = Keccak::v256();
            hasher.update(black_box(&data[..len]));
            let mut digest = [0u8; 32];
            hasher.finalize(&mut digest);
            black_box(digest);
        });
    }
    time!("Sha3::v256 of 1024 bytes", 10_000, {
        let mut hasher = Sha3::v256();
        hasher.update(black_box(&data[..1024]));
        let mut digest = [0u8; 32];
        hasher.finalize(&mut digest);
        black_box(digest);
    });
    time!("Sha3::v512 of 1024 bytes", 10_000, {
        let mut hasher = Sha3::v512();
        hasher.update(black_box(&data[..1024]));
        let mut digest = [0u8; 64];
        hasher.finalize(&mut digest);
        black_box(digest);
    });
    let mut hasher = Keccak::v256();
    time!("update with 13 bytes", 500_000, {
        hasher.update(black_box(&data[..13]));
    });
    let mut shake = Shake::v128();
    shake.update(&data[..100]);
    let mut out = [0u8; 1024];
    time!("Shake::v128, squeeze 32 bytes", 200_000, {
        shake.squeeze(black_box(&mut out[..32]));
    });
    time!("Shake::v128, squeeze 1024 bytes", 10_000, {
        shake.squeeze(black_box(&mut out));
    });
    time!("Kmac::v256, 32-byte key, 64 bytes", 50_000, {
        let mut kmac = Kmac::v256(black_box(&data[..32]), b"");
        kmac.update(black_box(&data[..64]));
        let mut tag = [0u8; 32];
        kmac.finalize(&mut tag);
        black_box(tag);
    });
    time!("TupleHash::v128 of two 32-byte strings", 50_000, {
        let mut hasher = TupleHash::v128(b"");
        hasher.update(black_box(&data[..32]));
        hasher.update(black_box(&data[..32]));
        let mut digest = [0u8; 32];
        hasher.finalize(&mut digest);
        black_box(digest);
    });
    time!("ParallelHash::v128 of 1048576 bytes", 20, {
        let mut hasher = ParallelHash::v128(b"", 8192);
        hasher.update(black_box(&data));
        let mut digest = [0u8; 32];
        hasher.finalize(&mut digest);
        black_box(digest);
    });
    let mut state = [0u64; 25];
    time!("keccakf", 200_000, {
        keccakf(black_box(&mut state));
    });
    black_box((state, out));
}
