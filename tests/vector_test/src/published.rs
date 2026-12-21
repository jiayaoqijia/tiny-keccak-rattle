// Copyright 2026 The tiny-keccak-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Outputs that others published: the Rust crate's own tests (tests/keccak.rs, tests/sha3.rs and tests/shake.rs), and
// NIST's example values for FIPS 202.

use crate::one::keccak256;
use tiny_keccak::{Hasher, Keccak, Sha3, Shake, Xof};

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.";

const LOREM_SHA3_512: &str = "f32a9423551351df0a07c0b8c20eb972367c398d61066038e16986448ebfbc3d\
                              15ede0ed3693e3905e9a8c601d9d002a06853b9797ef9ab10cbde1009c7d0f09";

const EMPTY_KECCAK_256: &str = "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470";
const HELLO_SHA3_256: &str = "3338be694f50c5f338814986cdf0686453a888b84f424d792af4b9202398f392";

fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut out = String::new();
    for &byte in bytes {
        out.push(digits[(byte >> 4) as usize] as char);
        out.push(digits[(byte & 15) as usize] as char);
    }
    out
}

pub fn same(what: &str, output: &[u8], wanted: &str) -> usize {
    if hex(output) == wanted {
        0
    } else {
        println!("wrong: {}", what);
        1
    }
}

pub fn of<H: Hasher>(mut hasher: H, pieces: &[&[u8]], size: usize) -> Vec<u8> {
    for piece in pieces {
        hasher.update(piece);
    }
    let mut output = vec![0u8; size];
    hasher.finalize(&mut output);
    output
}

/// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    let mut wrong = 0;
    let mut all = 0;
    let mut case = |what: &str, output: &[u8], wanted: &str| {
        wrong += same(what, output, wanted);
        all += 1;
    };

    // The crate's tests/keccak.rs. The second writes the digest over the message.
    case("empty_keccak", &of(Keccak::v256(), &[], 32), EMPTY_KECCAK_256);
    case("keccak256 of nothing", &keccak256(b""), EMPTY_KECCAK_256);
    let mut in_and_out = [0u8; 32];
    for i in 1..6 {
        in_and_out[i as usize - 1] = i;
    }
    let mut keccak = Keccak::v256();
    keccak.update(&in_and_out[0..5]);
    keccak.finalize(&mut in_and_out);
    case(
        "string_keccak_256",
        &in_and_out,
        "7d87c5ea75f7378bb701e404c50639161af3eff66293e9f375b5f17eb50476f4",
    );

    // The crate's tests/sha3.rs
    case(
        "empty_sha3_256",
        &of(Sha3::v256(), &[], 32),
        "a7ffc6f8bf1ed76651c14756a061d662f580ff4de43b49fa82d80a4b80f8434a",
    );
    case("hello_sha3_256", &of(Sha3::v256(), &[b"hello"], 32), HELLO_SHA3_256);
    case("hello_sha3_256_parts", &of(Sha3::v256(), &[b"hell", b"o"], 32), HELLO_SHA3_256);
    case("hello_sha3_256_parts5", &of(Sha3::v256(), &[b"h", b"e", b"l", b"l", b"o"], 32), HELLO_SHA3_256);
    case("long_string_sha3_512", &of(Sha3::v512(), &[LOREM.as_bytes()], 64), LOREM_SHA3_512);
    let (first, second) = LOREM.as_bytes().split_at(206);
    case("long_string_sha3_512_parts", &of(Sha3::v512(), &[first, second], 64), LOREM_SHA3_512);

    // The crate's tests/shake.rs: the sixteenth piece of 32 bytes, for no message and for 200 bytes of 0xa3
    let mut shake = Shake::v128();
    let mut output = [0u8; 32];
    for _ in 0..16 {
        shake.squeeze(&mut output);
    }
    case("shake_xof_one", &output, "43e41b45a653f2a5c4492c1add544512dda2529833462b71a41a45be97290b6f");
    let mut shake = Shake::v128();
    for _ in 0..10 {
        shake.update(&[0xa3; 20]);
    }
    for _ in 0..16 {
        shake.squeeze(&mut output);
    }
    case("shake_xof_two", &output, "44c9fb359fd56ac0a9a75a743cff6862f17d7259ab075216c0699511643b6439");

    // NIST's examples for FIPS 202: the message of no bits, for the six functions
    case(
        "SHA3-224 of nothing",
        &of(Sha3::v224(), &[], 28),
        "6b4e03423667dbb73b6e15454f0eb1abd4597f9a1b078e3f5b5a6bc7",
    );
    case(
        "SHA3-384 of nothing",
        &of(Sha3::v384(), &[], 48),
        "0c63a75b845e4f7d01107d852e4c2485c51a50aaaa94fc61995e71bbee983a2ac3713831264adb47fb6bd1e058d5f004",
    );
    case(
        "SHA3-512 of nothing",
        &of(Sha3::v512(), &[], 64),
        "a69f73cca23a9ac5c8b567dc185a756e97c982164fe25859e0d1dcc1475c80a6\
         15b2123af1f5f94c11e3e9402c3ac558f500199d95b6d3e301758586281dcd26",
    );
    case(
        "SHAKE128 of nothing",
        &of(Shake::v128(), &[], 32),
        "7f9c2ba4e88f827d616045507605853ed73b8093f6efbc88eb1a6eacfa66ef26",
    );
    case(
        "SHAKE256 of nothing",
        &of(Shake::v256(), &[], 64),
        "46b9dd2b0ba88d13233b3feb743eeb243fcd52ea62b81b82b50c27646ed5762f\
         d75dc4ddd8c0f200cb05019d67b592f6fc821c49479ab48640292eacb3b7c4be",
    );
    // and 1600 bits, which are 200 bytes of 0xa3
    case(
        "SHA3-256 of 200 bytes",
        &of(Sha3::v256(), &[&[0xa3; 200]], 32),
        "79f38adec5c20307a98ef76e8324afbfd46cfd81b22e3973c65fa1bd9de31787",
    );
    (wrong, all)
}
