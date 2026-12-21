# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## openssl-rattle

By the same author, under the GNU General Public License, version 3. Its [SHA-3 and
SHAKE](https://github.com/jiayaoqijia/openssl-rattle/tree/91a438bc630ae063cc45091753ec99c83462b6d1/crypto/sha3), at
commit `91a438b`, are the base of this library.

| Files in `tiny_keccak` | What was done |
|:--|:--|
| `proofs/Bits.antt`, `proofs/Giving.antt`, `proofs/Lists.antt`, `proofs/Mixing.antt`, `proofs/Permutation.antt`, `proofs/Round.antt`, `proofs/Taking.antt`, `proofs/Vectors.antt` | Copied. Only names, module paths and line breaks changed |
| `specs/Fips.antt` | Copied, and the four functions of the older Keccak added |
| `proofs/Checks.antt` | Copied, and examples of the encodings of SP 800-185 added |
| `src/keccakf.rt` | Copied from `src/keccak1600.rt`, with one name changed, and `keccakf` added |
| `src/lib.rt` | The sponge copied. The functions of OpenSSL's interface were removed, and the rest is no longer public |
| `specs/Internal.antt`, `specs/Lib.antt`, `proofs/Lib.antt`, `proofs/Invariants.antt`, `proofs/Padding.antt` | Adapted: the padding of the older Keccak and of cSHAKE, and the words for the functions of SP 800-185 |

These files have its copyright line. The others are new.

## evm-rattle

By the same author, under the same license. The permutation and its proof came to openssl-rattle from the [Keccak-256 in
evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7/keccak), which is
the same at commit `bce2977` as in the commit that openssl-rattle names. That is `src/keccakf.rt`, the part of
`specs/Fips.antt` for sections 3 to 3.4 of the standard, `proofs/Round.antt`, `proofs/Permutation.antt`, a part of
`proofs/Checks.antt`, and a lemma in `proofs/Mixing.antt`.

## OpenSSL

Copyright The OpenSSL Project Authors, under the [Apache License 2.0](licenses/openssl/LICENSE). The sponge in
`tiny_keccak/src/lib.rt` came to openssl-rattle from OpenSSL's `crypto/sha/sha3.c`, and from `SHA3_absorb` and
`SHA3_squeeze` in `crypto/sha/keccak1600.c`. It is a modified port, and says so at its top.

## The Rust crate `tiny-keccak`

By Marek Kotewicz, under [CC0 1.0](licenses/tiny-keccak/LICENSE).

| Files | Follow |
|:--|:--|
| `traits.rt`, `keccak.rt`, `sha3.rt`, `shake.rt`, `cshake.rt`, `kmac.rt`, `tuple_hash.rt` and `parallel_hash.rt` in `tiny_keccak/src` | The names and signatures of version 2.0.2 |
| `tiny_keccak/src/state.rt` | What the crate does if `update` follows `squeeze` |
| `tests/vector_test/src/published.rs`, `tests/vector_test/src/published800.rs` | The known answers of the crate's tests |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Standards

[FIPS 202](https://csrc.nist.gov/pubs/fips/202/final) and [NIST SP
800-185](https://csrc.nist.gov/pubs/sp/800/185/final), which `tiny_keccak/specs/Fips.antt` and
`tiny_keccak/specs/Sp800_185.antt` were written from, are in the public domain in the United States. The outputs in
`tests/vector_test/src` and `tiny_keccak/proofs/Vectors.antt` include NIST's examples for both, some of Python's
`hashlib`, and two of OpenSSL 3.0.13 for KMAC128.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
