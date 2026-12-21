// Copyright 2026 The tiny-keccak-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The outputs of one line of the test file, one after the other. tests/oracle compiles this file too, against the Rust
// crate, so both programs make the same calls.

use crate::bytes;
use crate::one::keccak256;
use tiny_keccak::{
    keccakf, CShake, Hasher, IntoXof, Keccak, Kmac, ParallelHash, Sha3, Shake, TupleHash, Xof,
};

pub fn digests(kind: u8, pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let data = bytes::bytes(pattern, seed, len);
    match kind {
        b'w' => whole(&data),
        b'p' => pieces(&data, &bytes::cuts(seed, len), seed),
        b's' => small(&data, (seed % 200 + 1) as usize),
        b'x' => stream(&data, &bytes::cuts(seed, len), seed),
        b'd' => duplex(&data, &bytes::cuts(seed, len), seed),
        b'c' => named(&data, &bytes::cuts(seed, len), seed),
        b'k' => keyed(&data, &bytes::cuts(seed, len), seed),
        b't' => tuple(&data, &bytes::cuts(seed, len), seed),
        b'b' => blocks(&data, &bytes::cuts(seed, len), seed),
        _ => permuted(&data, seed),
    }
}

fn finish<H: Hasher>(mut hasher: H, data: &[u8], size: usize, out: &mut Vec<u8>) {
    hasher.update(data);
    let mut digest = vec![0xeeu8; size];
    hasher.finalize(&mut digest);
    out.extend_from_slice(&digest);
}

/// One message at once, by all ten functions
fn whole(data: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(&keccak256(data));
    finish(Keccak::v224(), data, 28, &mut out);
    finish(Keccak::v256(), data, 32, &mut out);
    finish(Keccak::v384(), data, 48, &mut out);
    finish(Keccak::v512(), data, 64, &mut out);
    finish(Sha3::v224(), data, 28, &mut out);
    finish(Sha3::v256(), data, 32, &mut out);
    finish(Sha3::v384(), data, 48, &mut out);
    finish(Sha3::v512(), data, 64, &mut out);
    finish(Shake::v128(), data, 32, &mut out);
    finish(Shake::v256(), data, 64, &mut out);
    out
}

fn cut<H: Hasher + Clone>(mut hasher: H, data: &[u8], cuts: &[usize], seed: u64, out: &mut Vec<u8>) {
    let mut random = bytes::Random { state: seed };
    let mut from = 0;
    for (i, &to) in cuts.iter().enumerate() {
        hasher.update(&data[from..to]);
        from = to;
        if (seed >> i) % 4 == 0 {
            // A copy goes on in another way, and gives an output of some other length
            let mut other = hasher.clone();
            other.update(&data[..to / 2]);
            other.update(b"another ending");
            let mut digest = vec![0xeeu8; (random.next() % 420) as usize];
            other.finalize(&mut digest);
            out.extend_from_slice(&digest);
        }
    }
    let mut digest = vec![0xeeu8; (random.next() % 70) as usize];
    hasher.finalize(&mut digest);
    out.extend_from_slice(&digest);
}

/// The message in pieces, for outputs of any length, also none and more than a block
fn pieces(data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    cut(Keccak::v224(), data, cuts, seed, &mut out);
    cut(Keccak::v256(), data, cuts, seed ^ 1, &mut out);
    cut(Keccak::v384(), data, cuts, seed ^ 2, &mut out);
    cut(Keccak::v512(), data, cuts, seed ^ 3, &mut out);
    cut(Sha3::v224(), data, cuts, seed ^ 4, &mut out);
    cut(Sha3::v256(), data, cuts, seed ^ 5, &mut out);
    cut(Sha3::v384(), data, cuts, seed ^ 6, &mut out);
    cut(Sha3::v512(), data, cuts, seed ^ 7, &mut out);
    cut(Shake::v128(), data, cuts, seed ^ 8, &mut out);
    cut(Shake::v256(), data, cuts, seed ^ 9, &mut out);
    out
}

/// Pieces of one length
fn small(data: &[u8], piece: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut keccak = Keccak::v256();
    let mut sha3 = Sha3::v512();
    let mut shake = Shake::v128();
    for chunk in data.chunks(piece) {
        keccak.update(chunk);
        sha3.update(chunk);
        shake.update(chunk);
    }
    finish(keccak, b"", 32, &mut out);
    finish(sha3, b"", 64, &mut out);
    finish(shake, b"", piece, &mut out);
    out
}

fn squeezed(mut shake: Shake, data: &[u8], cuts: &[usize], seed: u64, out: &mut Vec<u8>) {
    let mut random = bytes::Random { state: seed };
    let mut from = 0;
    for &to in cuts {
        shake.update(&data[from..to]);
        from = to;
    }
    for _ in 0..random.next() % 9 {
        let size = match random.next() % 8 {
            0 => 0,
            1 => 136,
            2 => 168,
            3 => (random.next() % 700) as usize,
            _ => (random.next() % 40) as usize,
        };
        let mut piece = vec![0xeeu8; size];
        shake.squeeze(&mut piece);
        out.extend_from_slice(&piece);
        if random.next() % 5 == 0 {
            let mut end = vec![0xeeu8; (random.next() % 200) as usize];
            shake.clone().finalize(&mut end);
            out.extend_from_slice(&end);
        }
    }
    let mut end = vec![0xeeu8; (random.next() % 200) as usize];
    shake.finalize(&mut end);
    out.extend_from_slice(&end);
}

/// The output of SHAKE in pieces of any length
fn stream(data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    squeezed(Shake::v128(), data, cuts, seed, &mut out);
    squeezed(Shake::v256(), data, cuts, seed ^ 1, &mut out);
    out
}

fn turned(mut shake: Shake, data: &[u8], cuts: &[usize], seed: u64, out: &mut Vec<u8>) {
    let mut random = bytes::Random { state: seed };
    let mut from = 0;
    for &to in cuts {
        shake.update(&data[from..to]);
        from = to;
        let size = match random.next() % 6 {
            0 => 0,
            1 => 136,
            2 => 168,
            3 => 336,
            _ => (random.next() % 400) as usize,
        };
        let mut piece = vec![0xeeu8; size];
        if random.next() % 3 != 0 {
            shake.squeeze(&mut piece);
            out.extend_from_slice(&piece);
        }
        if random.next() % 4 == 0 {
            shake.squeeze(&mut piece);
            out.extend_from_slice(&piece);
        }
    }
    let mut end = vec![0xeeu8; (random.next() % 200) as usize];
    shake.finalize(&mut end);
    out.extend_from_slice(&end);
}

/// `update` after `squeeze`, which no standard defines: the crate goes on with the state as it is
fn duplex(data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    turned(Shake::v128(), data, cuts, seed, &mut out);
    turned(Shake::v256(), data, cuts, seed ^ 1, &mut out);
    out
}

/// The permutation alone, on the first 200 bytes and on random states
fn permuted(data: &[u8], seed: u64) -> Vec<u8> {
    let mut random = bytes::Random { state: seed };
    let mut out: Vec<u8> = Vec::new();
    let mut state = [0u64; 25];
    for (i, chunk) in data.chunks(8).take(25).enumerate() {
        let mut lane = [0u8; 8];
        lane[..chunk.len()].copy_from_slice(chunk);
        state[i] = u64::from_le_bytes(lane);
    }
    for _ in 0..3 {
        keccakf(&mut state);
        for lane in state {
            out.extend_from_slice(&lane.to_le_bytes());
        }
        for lane in state.iter_mut() {
            *lane = random.next();
        }
    }
    out
}

// ---- NIST SP 800-185

/// How many bytes `encode_string` gives for a string of `len` bytes
fn encoded(len: usize) -> usize {
    let mut bits = 8 * len;
    let mut size = 2;
    while bits >= 256 {
        bits /= 256;
        size += 1;
    }
    size + len
}

/// A string of 0 to 299 bytes, and mostly short
fn string(random: &mut bytes::Random) -> Vec<u8> {
    let len = match random.next() % 4 {
        0 => 0,
        1 => random.next() % 300,
        _ => random.next() % 40,
    };
    let seed = random.next();
    bytes::bytes(2, seed, len as usize)
}

/// Makes `last` longer by one byte if the strings, which `before` bytes and the rate precede, fill whole blocks.
/// There the Rust crate puts a block between them and the message that SP 800-185 doesn't have, so it gives another
/// output. `published.rs` has that case, with OpenSSL's output.
fn apart(before: usize, last: &mut Vec<u8>, rate: usize) {
    if (2 + before + encoded(last.len())) % rate == 0 {
        last.push(7);
    }
}

fn feed<H: Hasher>(hasher: &mut H, data: &[u8], cuts: &[usize]) {
    let mut from = 0;
    for &to in cuts {
        hasher.update(&data[from..to]);
        from = to;
    }
}

fn ending<H: Hasher>(hasher: H, random: &mut bytes::Random, out: &mut Vec<u8>) {
    let mut digest = vec![0xeeu8; (random.next() % 300) as usize];
    hasher.finalize(&mut digest);
    out.extend_from_slice(&digest);
}

fn squeezes<X: Xof>(mut xof: X, random: &mut bytes::Random, out: &mut Vec<u8>) {
    for _ in 0..random.next() % 5 {
        let mut piece = vec![0xeeu8; (random.next() % 200) as usize];
        xof.squeeze(&mut piece);
        out.extend_from_slice(&piece);
    }
}

/// cSHAKE with names and customization strings of any length, also none
fn named(data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut random = bytes::Random { state: seed };
    let mut out: Vec<u8> = Vec::new();
    for rate in [168, 136] {
        let name = string(&mut random);
        let mut custom = string(&mut random);
        if name.len() + custom.len() != 0 {
            apart(encoded(name.len()), &mut custom, rate);
        }
        let mut cshake = if rate == 168 { CShake::v128(&name, &custom) } else { CShake::v256(&name, &custom) };
        feed(&mut cshake, data, cuts);
        ending(cshake.clone(), &mut random, &mut out);
        squeezes(cshake, &mut random, &mut out);
    }
    out
}

/// KMAC, with a length and without one
fn keyed(data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut random = bytes::Random { state: seed };
    let mut out: Vec<u8> = Vec::new();
    for rate in [168, 136] {
        let mut key = string(&mut random);
        apart(0, &mut key, rate);
        let mut custom = string(&mut random);
        apart(encoded(4), &mut custom, rate);
        let mut kmac = if rate == 168 { Kmac::v128(&key, &custom) } else { Kmac::v256(&key, &custom) };
        feed(&mut kmac, data, cuts);
        ending(kmac.clone(), &mut random, &mut out);
        squeezes(kmac.into_xof(), &mut random, &mut out);
    }
    out
}

/// TupleHash, where each piece is a string of the list
fn tuple(data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut random = bytes::Random { state: seed };
    let mut out: Vec<u8> = Vec::new();
    for rate in [168, 136] {
        let mut custom = string(&mut random);
        apart(encoded(9), &mut custom, rate);
        let mut hasher = if rate == 168 { TupleHash::v128(&custom) } else { TupleHash::v256(&custom) };
        feed(&mut hasher, data, cuts);
        ending(hasher.clone(), &mut random, &mut out);
        squeezes(hasher.into_xof(), &mut random, &mut out);
    }
    out
}

/// ParallelHash with blocks of any size
fn blocks(data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut random = bytes::Random { state: seed };
    let mut out: Vec<u8> = Vec::new();
    for rate in [168, 136] {
        let mut custom = string(&mut random);
        apart(encoded(12), &mut custom, rate);
        let size = match random.next() % 4 {
            0 => 1 + random.next() % 16,
            1 => 8192,
            2 => data.len() as u64 / 2 + 1,
            _ => 1 + random.next() % 500,
        } as usize;
        let size = if size == 0 { 1 } else { size };
        let mut hasher =
            if rate == 168 { ParallelHash::v128(&custom, size) } else { ParallelHash::v256(&custom, size) };
        feed(&mut hasher, data, cuts);
        ending(hasher.clone(), &mut random, &mut out);
        squeezes(hasher.into_xof(), &mut random, &mut out);
    }
    out
}
