// Copyright 2026 The tiny-keccak-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `tiny-keccak` 2.0.2 gives.
//!
//! A line is `KIND PATTERN SEED LENGTH` in base 10, and then the bytes of `cases.rs` in hexadecimal. PATTERN, SEED and
//! LENGTH name the message and its pieces (`bytes.rs`). The kinds are:
//!
//! - `w`: one message at once, by `keccak256` and the ten functions
//! - `p`: the message in pieces, by the ten functions, with copies that go on in another way and outputs of any length
//! - `s`: the message in pieces of one length from 1 to 200 bytes
//! - `x`: the output of SHAKE in pieces of any length
//! - `d`: `update` after `squeeze`
//! - `f`: the permutation alone
//! - `c`, `k`, `t` and `b`: cSHAKE, KMAC, TupleHash and ParallelHash, each in pieces

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;
mod one;

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261221 };

    // The crate and SP 800-185 differ where a key fills its block, which `cases.rs` keeps out. The second output is
    // OpenSSL's.
    let mut kmac = tiny_keccak::Kmac::v128(&bytes::bytes(4, 0, 163), b"");
    let mut output = [0u8; 32];
    tiny_keccak::Hasher::update(&mut kmac, b"abc");
    tiny_keccak::Hasher::finalize(kmac, &mut output);
    println!("KMAC128 with a key of 163 bytes: {:02x?} here, and [47, ad, da, 6d, 66, ef, 25, 9b] by OpenSSL", &output[..8]);

    // All lengths to past four blocks of the largest rate, so that each rate has its lengths around one, two and
    // three blocks
    let mut lengths: Vec<usize> = (0..=700).collect();
    lengths.extend([1024, 4096, 65_535, 65_536, 65_537, 1 << 20, 3_000_001]);
    for _ in 0..150 {
        lengths.push((700 + random.next() % 20_000) as usize);
    }
    for len in lengths {
        for pattern in [2, 4, len as u64 % 2] {
            for kind in [b'w', b'p', b's', b'x', b'd', b'f', b'c', b'k', b't', b'b'] {
                let seed = random.next();
                write!(out, "{} {pattern} {seed} {len} ", kind as char).unwrap();
                for byte in cases::digests(kind, pattern, seed, len) {
                    write!(out, "{byte:02x}").unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
}
