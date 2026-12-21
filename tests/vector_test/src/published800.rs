// Copyright 2026 The tiny-keccak-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Outputs for the functions of NIST SP 800-185 that others published: those of the Rust crate's own tests
// (tests/cshake.rs, tests/kmac.rs, tests/tuple_hash.rs and tests/parallel_hash.rs), most of which are NIST's samples,
// and two that OpenSSL 3.0.13 gave.

use crate::published::{of, same};
use tiny_keccak::{CShake, IntoXof, Kmac, ParallelHash, TupleHash, Xof};

fn first<X: Xof>(mut xof: X, size: usize) -> Vec<u8> {
    let mut output = vec![0u8; size];
    xof.squeeze(&mut output);
    output
}

fn with<H: tiny_keccak::Hasher>(mut hasher: H, piece: &[u8]) -> H {
    hasher.update(piece);
    hasher
}

/// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    let mut wrong = 0;
    let mut all = 0;
    let mut case = |what: &str, output: &[u8], wanted: &str| {
        wrong += same(what, output, wanted);
        all += 1;
    };
    let long = crate::bytes::bytes(4, 0, 200);
    let mut key = [0u8; 32];
    key.copy_from_slice(&long[0x40..0x60]);
    // The bytes 0 to 7, 16 to 23, and 32 to 39
    let mut eights: Vec<u8> = Vec::new();
    for i in [0usize, 16, 32] {
        eights.extend_from_slice(&long[i..i + 8]);
    }
    case(
        "test_cshake128_one",
        &of(CShake::v128(b"", b"Email Signature"), &[&long[..4]], 32),
        "c1c36925b6409a04f1b504fcbca9d82b4017277cb5ed2b2065fc1d3814d5aaf5",
    );
    case(
        "test_cshake128_two",
        &of(CShake::v128(b"", b"Email Signature"), &[&long], 32),
        "c5221d50e4f822d96a2e8881a961420f294b7b24fe3d2094baed2c6524cc166b",
    );
    case(
        "test_cshake256_one",
        &of(CShake::v256(b"", b"Email Signature"), &[&long[..4]], 64),
        "d008828e2b80ac9d2218ffee1d070c48b8e4c87bff32c9699d5b6896eee0edd1\
         64020e2be0560858d9c00c037e34a96937c561a74c412bb4c746469527281c8c",
    );
    case(
        "test_cshake256_two",
        &of(CShake::v256(b"", b"Email Signature"), &[&long], 64),
        "07dc27b11e51fbac75bc7b3c1d983e8b4b85fb1defaf218912ac864302730917\
         27f42b17ed1df63e8ec118f04b23633c1dfb1574c8fb55cb45da8e25afb092bb",
    );
    let mut shake = CShake::v128(b"", b"");
    let mut output = [0u8; 32];
    for _ in 0..16 {
        shake.squeeze(&mut output);
    }
    case("test_cshake_as_shake", &output, "43e41b45a653f2a5c4492c1add544512dda2529833462b71a41a45be97290b6f");
    case(
        "test_kmac128_one",
        &of(Kmac::v128(&key, b""), &[&long[..4]], 32),
        "e5780b0d3ea6f7d3a429c5706aa43a00fadbd7d49628839e3187243f456ee14e",
    );
    case(
        "test_kmac128_two",
        &of(Kmac::v128(&key, b"My Tagged Application"), &[&long[..4]], 32),
        "3b1fba963cd8b0b59e8c1a6d71888b7143651af8ba0a7070c0979e2811324aa5",
    );
    case(
        "test_kmac128_three",
        &of(Kmac::v128(&key, b"My Tagged Application"), &[&long], 32),
        "1f5b4e6cca02209e0dcb5ca635b89a15e271ecc760071dfd805faa38f9729230",
    );
    case(
        "test_kmac256_one",
        &of(Kmac::v256(&key, b"My Tagged Application"), &[&long[..4]], 64),
        "20c570c31346f703c9ac36c61c03cb64c3970d0cfc787e9b79599d273a68d2f7\
         f69d4cc3de9d104a351689f27cf6f5951f0103f33f4f24871024d9c27773a8dd",
    );
    case(
        "test_kmac256_two",
        &of(Kmac::v256(&key, b""), &[&long], 64),
        "75358cf39e41494e949707927cee0af20a3ff553904c86b08f21cc414bcfd691\
         589d27cf5e15369cbbff8b9a4c2eb17800855d0235ff635da82533ec6b759b69",
    );
    case(
        "test_kmac256_three",
        &of(Kmac::v256(&key, b"My Tagged Application"), &[&long], 64),
        "b58618f71f92e1d56c1b8c55ddd7cd188b97b4ca4d99831eb2699a837da2e4d9\
         70fbacfde50033aea585f1a2708510c32d07880801bd182898fe476876fc8965",
    );
    case(
        "test_kmac128_xof_one",
        &first(with(Kmac::v128(&key, b""), &long[..4]).into_xof(), 32),
        "cd83740bbd92ccc8cf032b1481a0f4460e7ca9dd12b08a0c4031178bacd6ec35",
    );
    case(
        "test_kmac128_xof_two",
        &first(with(Kmac::v128(&key, b"My Tagged Application"), &long[..4]).into_xof(), 32),
        "31a44527b4ed9f5c6101d11de6d26f0620aa5c341def41299657fe9df1a3b16c",
    );
    case(
        "test_kmac128_xof_three",
        &first(with(Kmac::v128(&key, b"My Tagged Application"), &long).into_xof(), 32),
        "47026c7cd793084aa0283c253ef658490c0db61438b8326fe9bddf281b83ae0f",
    );
    case(
        "test_kmac256_xof_one",
        &first(with(Kmac::v256(&key, b"My Tagged Application"), &long[..4]).into_xof(), 64),
        "1755133f1534752aad0748f2c706fb5c784512cab835cd15676b16c0c6647fa9\
         6faa7af634a0bf8ff6df39374fa00fad9a39e322a7c92065a64eb1fb0801eb2b",
    );
    case(
        "test_kmac256_xof_two",
        &first(with(Kmac::v256(&key, b""), &long).into_xof(), 64),
        "ff7b171f1e8a2b24683eed37830ee797538ba8dc563f6da1e667391a75edc02c\
         a633079f81ce12a25f45615ec89972031d18337331d24ceb8f8ca8e6a19fd98b",
    );
    case(
        "test_kmac256_xof_three",
        &first(with(Kmac::v256(&key, b"My Tagged Application"), &long).into_xof(), 64),
        "d5be731c954ed7732846bb59dbe3a8e30f83e77a4bff4459f2f1c2b4ecebb8ce\
         67ba01c62e8ab8578d2d499bd1bb276768781190020a306a97de281dcc30305d",
    );
    case(
        "test_tuple_hash128_one",
        &of(TupleHash::v128(b""), &[&long[..3], &long[16..22]], 32),
        "c5d8786c1afb9b82111ab34b65b2c0048fa64e6d48e263264ce1707d3ffc8ed1",
    );
    case(
        "test_tuple_hash128_two",
        &of(TupleHash::v128(b"My Tuple App"), &[&long[..3], &long[16..22]], 32),
        "75cdb20ff4db1154e841d758e24160c54bae86eb8c13e7f5f40eb35588e96dfb",
    );
    case(
        "test_tuple_hash128_three",
        &of(TupleHash::v128(b"My Tuple App"), &[&long[..3], &long[16..22], &long[32..41]], 32),
        "e60f202c89a2631eda8d4c588ca5fd07f39e5151998deccf973adb3804bb6e84",
    );
    case(
        "test_tuple_hash256",
        &of(TupleHash::v256(b""), &[&long[..3], &long[16..22]], 64),
        "cfb7058caca5e668f81a12a20a2195ce97a925f1dba3e7449a56f82201ec6073\
         11ac2696b1ab5ea2352df1423bde7bd4bb78c9aed1a853c78672f9eb23bbe194",
    );
    case(
        "test_tuple_hash256_two",
        &of(TupleHash::v256(b"My Tuple App"), &[&long[..3], &long[16..22]], 64),
        "147c2191d5ed7efd98dbd96d7ab5a11692576f5fe2a5065f3e33de6bba9f3aa1\
         c4e9a068a289c61c95aab30aee1e410b0b607de3620e24a4e3bf9852a1d4367e",
    );
    case(
        "test_tuple_hash256_three",
        &of(TupleHash::v256(b"My Tuple App"), &[&long[..3], &long[16..22], &long[32..41]], 64),
        "45000be63f9b6bfd89f54717670f69a9bc763591a4f05c50d68891a744bcc6e7\
         d6d5b5e82c018da999ed35b0bb49c9678e526abd8e85c13ed254021db9e790ce",
    );
    case(
        "test_parallel_hash128_one",
        &of(ParallelHash::v128(b"", 8), &[&eights], 32),
        "ba8dc1d1d979331d3f813603c67f72609ab5e44b94a0b8f9af46514454a2b4f5",
    );
    case(
        "test_parallel_hash128_two",
        &of(ParallelHash::v128(b"Parallel Data", 8), &[&eights], 32),
        "fc484dcb3f84dceedc353438151bee58157d6efed0445a81f165e495795b7206",
    );
    case(
        "test_parallel_hash128_three",
        &of(ParallelHash::v128(b"", 8), &[&eights[..13], &eights[13..]], 32),
        "ba8dc1d1d979331d3f813603c67f72609ab5e44b94a0b8f9af46514454a2b4f5",
    );
    case(
        "test_parallel_hash256_one",
        &of(ParallelHash::v256(b"", 8), &[&eights], 64),
        "bc1ef124da34495e948ead207dd9842235da432d2bbc54b4c110e64c45110553\
         1b7f2a3e0ce055c02805e7c2de1fb746af97a1dd01f43b824e31b87612410429",
    );
    case(
        "test_parallel_hash256_two",
        &of(ParallelHash::v256(b"Parallel Data", 8), &[&eights], 64),
        "cdf15289b54f6212b4bc270528b49526006dd9b54e2b6add1ef6900dda3963bb\
         33a72491f236969ca8afaea29c682d47a393c065b38e29fae651a2091c833110",
    );
    case(
        "test_parallel_hash256_three",
        &of(ParallelHash::v256(b"", 8), &[&eights[..13], &eights[13..]], 64),
        "bc1ef124da34495e948ead207dd9842235da432d2bbc54b4c110e64c45110553\
         1b7f2a3e0ce055c02805e7c2de1fb746af97a1dd01f43b824e31b87612410429",
    );

    // `openssl mac -macopt hexkey:000102..a2 -macopt size:32 KMAC128`, for the message "abc". The key has 163 bytes,
    // which makes a whole block of 168 with what `bytepad` puts before it. The Rust crate adds a block there and gives
    // another output. The second has the customization string "CCCCC" too.
    case(
        "KMAC128 with a key that fills its block",
        &of(Kmac::v128(&long[..163], b""), &[b"abc"], 32),
        "47adda6d66ef259bee230d931fc60e2a467d87be6f8083dce46897681abd7667",
    );
    case(
        "the same with a customization string",
        &of(Kmac::v128(&long[..163], b"CCCCC"), &[b"abc"], 32),
        "993fb86bed0b586abfcd739bc2c9a31e1d315f1d9dd2f70711e576641d13da46",
    );
    (wrong, all)
}
