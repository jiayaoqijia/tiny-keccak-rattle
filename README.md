<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">tiny-keccak-rattle</h1>

<p align="center">
  <strong>Keccak-256, SHA-3, SHAKE and KMAC, proved equal to FIPS 202 and SP 800-185</strong>
  <br />
  The Rust crate <a href="https://github.com/debris/tiny-keccak"><code>tiny-keccak</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20tiny--keccak%202.0.2-25%2C740%20cases-blue" alt="tested against tiny-keccak 2.0.2: 25,740 cases" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/debris/tiny-keccak"><img src="https://img.shields.io/badge/port%20of-tiny--keccak-dea584?logo=rust&amp;logoColor=white" alt="port of: tiny-keccak" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!IMPORTANT]
> **What is tested and not proved:** what `update` does after `squeeze`, which no standard defines, that the results
> are those of the Rust crate, and the speed. **What is missing:** `KangarooTwelve`, the crate's `keccakp` for 12
> rounds, and a `no_std` build. **Don't use `Kmac` with a real key.** Nothing is claimed about timing, and traces of the
> key stay in memory.

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

Ethereum hashes with Keccak-256, which isn't SHA3-256: one byte of padding differs, and so does every digest. This
library has both, with the interface of the Rust crate, and a proof of which is which.

```rust
use tiny_keccak::{keccak256, Hasher, Keccak, Sha3, Shake, TupleHash, Xof};

/// The hash of two words one after the other, as in a mapping's slot or a tree of hashes. Nothing is copied.
#[total]
pub fn hash_pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32]
    ensures { result ≡ keccak256_of (left.now ++ right.now) }
{
    let mut hasher = Keccak::v256();
    hasher.update(left);
    hasher.update(right);
    let mut digest = [0; 32];
    hasher.finalize(&mut digest);
    digest
}
```

This is from the [example](example/src/main.rt), where `keccak256_of` is the definition of Keccak-256. The build proves
the `ensures`.

| Claim | Basis |
|:--|:--|
| The outputs are those that [FIPS 202](https://csrc.nist.gov/pubs/fips/202/final) and [SP 800-185](https://csrc.nist.gov/pubs/sp/800/185/final) define, for every message, output length, key, name and customization string of whole bytes | **Proved** |
| Neither the way to cut the message into pieces nor the way to cut the output changes the bytes | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the Rust crate, in 25,740 cases, and 48 published outputs | **Tested** |
| It takes 9 to 27 % less time than the Rust crate | **Measured**, on one shared machine |
| The time of a call doesn't depend on the message or the key | **No claim** |

**Related work.** Others have written these functions in Rattle, too:

- [mikekelly/rattle-sha3](https://github.com/mikekelly/rattle-sha3/tree/306f846ac1fc80137480cd11fafdcac2fcd80693) has
  SHA-3 and SHAKE, ported from Microsoft's SymCrypt, with proofs against FIPS 202, also for messages and outputs in
  pieces.
- [joshuaTTL/evm-rattle](https://github.com/joshuaTTL/evm-rattle/tree/1d129db617c9990e59bea24f4829e3adf5fc7452/keccak)
  has a proved Keccak-256 in an interpreter for Ethereum.
- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/keccak256)
  has Keccak-256 and SHA3-256 of a whole message, each proved equal to a specification.
- [mlkem-rattle](https://github.com/kriskwiatkowski/mlkem-rattle/blob/708e7c8e8247e6160eacac63cec3341ca279d354/src/keccak.rt)
  and [Rattle-Solana-Client](https://github.com/RattleSolana/Rattle-Solana-Client/blob/3527d4f10bc48b5024f413d5d74911910d9c6e9a/lib/Crypto/Keccak.rt)
  have a Keccak for their own use.

The permutation, the sponge and most of their proofs come from [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle)
and [evm-rattle](https://github.com/jiayaoqijia/evm-rattle), by the same author. This library adds the interface of the
Rust crate, and the functions of SP 800-185. Rattle's own library has no hash of this family.

## Features

- **The interface of `tiny-keccak` 2.0.2**: `Hasher`, `Xof` and `IntoXof`, for `Keccak`, `Sha3`, `Shake`, `CShake`,
  `Kmac`, `TupleHash` and `ParallelHash`, and the permutation `keccakf`.
- **`keccak256`**, which hashes a message at once. The Rust crate doesn't have it.
- **Proved from definitions** that have the section numbers of the standards, and that the proof checker runs on known
  answers.
- **SP 800-185 to the letter**, also in [a case where the Rust crate differs](#where-the-rust-crate-differs-from-the-standard).
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/tiny-keccak-rattle.git
cd tiny-keccak-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/keccak.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/keccak.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute or two.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "tiny_keccak_rattle")
local_path_override(module_name = "tiny_keccak_rattle", path = "../tiny-keccak-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@tiny_keccak_rattle//tiny_keccak",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on
definitions of the two standards on numbers and lists of bytes, [`Fips.antt`](tiny_keccak/specs/Fips.antt) and
[`Sp800_185.antt`](tiny_keccak/specs/Sp800_185.antt), with the section next to each part. These are the main ones:

```
-- Section 5.2: KECCAK[c] (N, d), where N is `message` and then the bits `suffix`, and d is 8 * n
keccak c message suffix n =
  let r = rate c in take n (squeeze r (absorbed r suffix message) (n / r + 1))

keccak256 message = keccak 512 message [] 32            -- Ethereum's: no bits after the message
sha3_256 message = keccak 512 message [ 0, 1 ] 32
shake128 message n = keccak 256 message [ 1, 1, 1, 1 ] n

-- SP 800-185, section 4
kmac c key message n custom =
  cshake c (bytepad (encode_string key) (rate c) ++ message ++ right_encode (8 * n)) n kmac_name custom
```

The bytes 0x01, 0x06 and 0x1f, which start the padding in the code, aren't in the definition. It has the bits that the
standard appends to the message, and packs them into bytes. The proof checker computes [known
answers](tiny_keccak/proofs/Vectors.antt) from the definition, without any of the code: NIST's examples for the empty
message and for 1600 bits, and some of Python's `hashlib`. Another [proof](tiny_keccak/proofs/Bits.antt) shows that the
five steps of the permutation, written on lanes of 64 bits, are the standard's steps on single bits.

```mermaid
flowchart LR
    src["<b>tiny_keccak/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>tiny_keccak/specs</b><br/>FIPS 202 and SP 800-185"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>tiny_keccak/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a hasher by the message that it has taken and the bytes that it has given.

| Function | Promise |
|:--|:--|
| `Keccak::v256()` and the others | The hasher has taken nothing, and its capacity and padding are those of its function |
| `update` | The input is added to the message. `TupleHash` adds it to its list, as a string of its own |
| `finalize` | The buffer gets the output of its length for the message. After `squeeze`, it gets the bytes that follow |
| `squeeze` | The buffer gets the next bytes, so that all the pieces together are the start of the output |
| `into_xof` | The same message, ended for an output of any length |
| `keccakf` | KECCAK-f[1600] of the state |
| `keccak256` | Keccak-256 of the data |

**A buffer of another length than the digest's** is no error, as in the crate. `Keccak::v256()` fills any buffer with
the first bytes of the sponge's output, so a buffer of 20 bytes gets the first 20 of the digest, and one of 64 bytes
gets 32 more that no standard defines. For `Kmac`, `TupleHash` and `ParallelHash` the length is part of what is hashed,
so another length gives other bytes.

`ParallelHash` counts blocks modulo 2^128. [A lemma](tiny_keccak/specs/Lemmas.antt) shows that this is the standard's
function for every message below 2^128 bytes. Its contracts need a block size above 0, where the crate would panic.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare the two files with the standards, and read the contracts of the functions that you use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time, and nothing about security.** That nobody can find two messages with one digest is
an assumption about the standard. A hasher isn't overwritten when it goes away. A program can still end because it has
no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 736 | 525 | 2,479 |

More than half of the proofs came with the sponge from openssl-rattle.

## Design

```mermaid
flowchart LR
    msg["pieces of<br/>the message"] --> buf["<b>buffer</b><br/>less than a block"]
    msg --> absorb["<b>absorb</b><br/>a block into the state"]
    buf -- "when full" --> absorb
    buf -- "at the end" --> pad["<b>padding</b><br/>0x01, 0x06, 0x1f or 0x04,<br/>zeros, 0x80"]
    pad --> absorb
    absorb --> f["<b>keccakf</b><br/>24 rounds"]
    f --> state["state<br/>25 lanes"]
    state --> absorb
    state --> out["next bytes<br/>of the output"]
    out -- "at the end of a block" --> f
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class buf,pad,absorb,f step
    class out done
```

All the hashers are one sponge with another rate and padding byte. `CShake` starts it with the two strings, `Kmac` adds
the key, `TupleHash` adds each string with its length, and `ParallelHash` feeds it the hashes of the blocks. So each of
them has a contract over the contract of the sponge, and none looks into the state.

Two rounds of the permutation are written out in one turn of its loop, and take the 25 lanes from one set of variables
to another. A round is a macro, since a function on arrays would copy the state. The buffer is separate from the state,
as in OpenSSL, so a block is absorbed at once.

## API

| Part | Available |
|:--|:--|
| Traits | `Hasher` with `update` and `finalize`, `Xof` with `squeeze`, `IntoXof` with `into_xof` |
| `Keccak`, `Sha3` | `v224`, `v256`, `v384`, `v512` |
| `Shake`, `CShake` | `v128`, `v256` |
| `Kmac`, `TupleHash`, `ParallelHash` | `v128`, `v256`, and the types `KmacXof`, `TupleHashXof`, `ParallelHashXof` |
| `keccakf` | The permutation of 25 lanes |
| Not in the Rust crate | `keccak256` |

As in the crate, the methods come from the traits, so your code has to `use tiny_keccak::Hasher`. All hashers are
`Clone`, as in the crate, and also `Copy`.

### What is missing

- `KangarooTwelve`, `KangarooTwelveXof` and `keccakp`, which has 12 rounds.
- The crate's features. Every function is always there.
- A `no_std` build.

### What differs

- `ParallelHash` asks for a block size above 0. The crate takes 0, and panics in the first `update`.
- A hasher takes about 800 bytes, and the crate's about 200, because the buffer and the output have their own places.

### Where the Rust crate differs from the standard

`CShake` and `Kmac` pad their strings with zeros to whole blocks (`bytepad` in SP 800-185, section 2.3.3). If the
strings fill the blocks already, the standard adds nothing. The crate runs the permutation once more there, and gives
another output. For KMAC128 that happens with a key of 163 bytes, then 331, 499 and so on.

| KMAC128 of `abc`, with the key 0x00, 0x01, ... 0xa2 | The first 8 bytes of 32 |
|:--|:--|
| `tiny-keccak` 2.0.2 | `ff37c8ed9d1e5146` |
| OpenSSL 3.0.13 | `47adda6d66ef259b` |
| This library | `47adda6d66ef259b` |

The test cases against the crate leave these lengths out, and OpenSSL's outputs are among the published ones.

## Use it with an AI model

[`skills/tiny-keccak-rattle`](skills/tiny-keccak-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model which of the functions to take, how to add the library to a
project, what each function promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/tiny-keccak-rattle
/plugin install tiny-keccak-rattle@tiny-keccak-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/tiny-keccak-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that computes the storage slot of a mapping's entry in Solidity, and prove which bytes are hashed.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`tiny_keccak/src`](tiny_keccak/src) | The code, with its contracts |
| [`tiny_keccak/specs`](tiny_keccak/specs) | The two standards as definitions, and the words of the contracts |
| [`tiny_keccak/proofs`](tiny_keccak/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 25,740 cases, and compares each with what the Rust crate 2.0.2 gives. There are ten kinds,
with the same number of each:

- a message at once, by `keccak256` and the ten functions of FIPS 202
- a message in random pieces, with copies of the hasher that go on in another way, and outputs of any length
- pieces of one length from 1 to 200 bytes
- the output of SHAKE in random pieces
- `update` after `squeeze`
- the permutation alone
- one kind each for cSHAKE, KMAC, TupleHash and ParallelHash, in pieces, with keys, names, customization strings and
  block sizes of many lengths, and with and without `into_xof`

The lengths are all from 0 to 700, which is past four blocks of the largest rate, some around 4 KiB, 64 KiB and 1 MiB,
3,000,001, and 150 random ones up to 20,699.

The same program checks 48 published outputs: the known answers in the Rust crate's own tests, NIST's examples for the
messages of 0 and 1600 bits, and OpenSSL's two for KMAC128. NIST's larger files of test vectors (CAVP) weren't used. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-one planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `Keccak::v256` pads with SHA-3's 0x06
- `Sha3::v256` pads with the older Keccak's 0x01, and so does `Sha3::v224`, which is a bug of its own
- `Shake::v128` pads with SHA-3's 0x06
- `CShake` pads with SHAKE's 0x1f
- `Sha3::v384` has the rate of 512
- `Shake::v256` has the rate of 128
- a lane is rotated by 43 and not by 44
- a digit of a round constant is wrong
- a lane of the step chi lacks the complement
- the last bit of the padding stands one byte early
- absorbing joins with "or" and not with "xor"
- a buffer that just gets full waits for the next piece
- a last whole block isn't absorbed
- the bytes after the last block are lost
- `squeeze` doesn't count what it gave
- `squeeze` writes each block over the last one
- `squeeze` pads again at each call
- `keccak256` uses `v512`
- `left_encode` counts one digit too few
- 256 is written as one digit
- `encode_string` gives the length in bytes and not in bits
- a full block of strings gets another block of zeros, as in the Rust crate
- `Kmac` ends with the length in bytes
- `Kmac` has another name than `KMAC`
- `KmacXof` ends with 1 and not with 0
- `TupleHash` ends with the length in bytes
- `TupleHashXof` ends with 8 and not with 0
- `ParallelHash` doesn't count its last block
- `ParallelHash` starts with the block size in bits
- `ParallelHashXof` ends with 1 and not with 0

Each refusal is over a contract that no longer follows, or over a value, such as 1 where a 6 should be. Some proofs name
the steps of the code, so a build also refuses a change that only has other steps. Five more bugs were refused for
that reason, and don't count here. Two more changes were refused, but do no harm: they put off hashing a full block.

</details>

**One planted bug passed the build**, and the test caught it: `update` after
`squeeze` runs the permutation once and not twice. No contract speaks of that call, and 2,239 of the test cases fail.

## Benchmarks

The lower the better. `Rust` is `tiny-keccak` 2.0.2, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the
last column lets Rust do that too.

| What | This library | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `keccak256` of 32 bytes | 551 ns | 649 ns | 638 ns |
| `keccak256` of 64 bytes | 552 ns | 646 ns | 643 ns |
| `keccak256` of 136 bytes | 1,021 ns | 1,272 ns | 1,266 ns |
| `keccak256` of 1,024 bytes | 3,784 ns | 5,069 ns | 4,913 ns |
| `Keccak::v256` of 4,096 bytes | 14.2 µs | 19.1 µs | 19.4 µs |
| `Keccak::v256` of 1,048,576 bytes | 3.54 ms | 4.73 ms | 4.84 ms |
| `Sha3::v256` of 1,024 bytes | 3,826 ns | 4,991 ns | 5,056 ns |
| `Sha3::v512` of 1,024 bytes | 6,989 ns | 9,382 ns | 9,337 ns |
| `update` with 13 bytes | 51 ns | 69 ns | 71 ns |
| `Shake::v128`, 32 more bytes | 92 ns | 124 ns | 123 ns |
| `Shake::v128`, 1,024 more bytes | 2,826 ns | 3,828 ns | 3,798 ns |
| `Kmac::v256`, a key of 32 bytes and 64 bytes | 1,752 ns | 1,974 ns | 1,970 ns |
| `TupleHash::v128` of two strings of 32 bytes | 1,247 ns | 1,365 ns | 1,361 ns |
| `ParallelHash::v128` of 1,048,576 bytes | 2.94 ms | 3.99 ms | 3.98 ms |
| `keccakf` | 460 ns | 611 ns | 617 ns |

The crate has no `keccak256`, so there the same three calls are timed. For long messages, that is 0.30 GB/s here and
0.22 GB/s in Rust.

**The machine was busy with other work**, a shared cloud machine with 32 virtual processors (Intel Xeon at 2.2 GHz). Each
value is the best of at least 120 runs, with the programs taking turns, and small differences mean nothing.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source. Faster Keccak exists: assembly, and
code that hashes several messages at once. None was measured.

## FAQ

### Do I want Keccak-256 or SHA3-256?

Keccak-256 for Ethereum and what follows it: addresses, function selectors, storage slots, the trie. SHA3-256 for
anything that says SHA-3 or FIPS 202. Both have the same permutation and capacity, and differ in one byte of padding,
0x01 and 0x06, because NIST added two bits after Keccak had won the competition and was in use.

### Can I use `Kmac` for real?

Not with a key that matters. The proofs say that its output is KMAC's. They say nothing about how long it takes, and
nobody has audited this code.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `tiny-keccak` or
[`sha3`](https://crates.io/crates/sha3) there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //tiny_keccak:tiny_keccak.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/tiny-keccak-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

tiny-keccak-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

- The interface follows [`tiny-keccak`](https://github.com/debris/tiny-keccak) by Marek Kotewicz, which is under CC0
  1.0. Its author has no part in this port.
- The sponge and its proof are from
  [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/91a438bc630ae063cc45091753ec99c83462b6d1/crypto/sha3)
  at commit `91a438b`, and its structure is OpenSSL's, under the Apache License 2.0.
- The permutation and its proof are from
  [evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7/keccak), as at
  commit `bce2977`.
- Keccak is by Guido Bertoni, Joan Daemen, Michaël Peeters and Gilles Van Assche.

[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where. The layout of this page follows
[mlkem-native](https://github.com/pq-code-package/mlkem-native) and [ETH2030](https://github.com/alt-research/eth2030).
