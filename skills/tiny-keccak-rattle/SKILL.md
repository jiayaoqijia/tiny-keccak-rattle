---
name: tiny-keccak-rattle
description: "Use tiny-keccak-rattle, the crate tiny-keccak 2.0.2 with proofs for Rattle: Keccak-256 as in Ethereum, SHA-3, SHAKE, cSHAKE, KMAC, TupleHash and ParallelHash. Use when Rattle code (.rt files) needs one of these hashes, an Ethereum address, function selector, storage slot or trie hash, when porting Rust code that uses the `tiny-keccak` crate, or when a proof has to say what such a digest is."
license: GPL-3.0-only
---

# tiny-keccak-rattle

Keccak and the functions built on it, with the interface of the Rust crate `tiny-keccak` 2.0.2. The contracts are proved
from FIPS 202 and NIST SP 800-185, so your proofs can build on them.

**Take the right function.** They differ in a byte of padding, and nothing fails if you take the wrong one:

| For | Take |
|:--|:--|
| Ethereum and Solidity: addresses, selectors, storage slots, the trie, what they call `keccak256` or once called `sha3` | `keccak256`, or `Keccak::v256()` |
| Anything that says SHA-3, SHA3-256 or FIPS 202 | `Sha3::v256()` |
| An output of any length | `Shake::v128()` or `Shake::v256()` |
| Several strings, where moving a byte from one to the next has to change the digest | `TupleHash` |

**Don't use `Kmac` with a real key**, and say so if the user asks for it. The proofs say what the output is, and nothing
about timing. Rustc, which is behind Rattle's compiler, can add branches that the source lacks, and traces of the key
stay in memory. For passwords, use neither, but a function made for them, such as Argon2.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `tiny-keccak-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/tiny-keccak-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "tiny_keccak_rattle")
   local_path_override(module_name = "tiny_keccak_rattle", path = "../tiny-keccak-rattle")
   ```

3. Add `"@tiny_keccak_rattle//tiny_keccak"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use tiny_keccak::{keccak256, Hasher, IntoXof, Keccak, Shake, TupleHash, Xof};

let at_once: [u8; 32] = keccak256(b"abc");

let mut hasher = Keccak::v256();
hasher.update(b"a");             // a &[u8]
hasher.update(b"bc");
let copy = hasher;               // hashers are `Copy`, and a copy goes on by itself
let mut digest = [0; 32];
hasher.finalize(&mut digest);    // takes the hasher
assert!(digest == at_once);

let mut shake = Shake::v128();
shake.update(b"seed");
let mut out = [0; 16];
shake.squeeze(&mut out);         // the first 16 bytes
shake.squeeze(&mut out);         // the next 16
```

- **The methods come from traits**: `update` and `finalize` need `Hasher`, `squeeze` needs `Xof`, and `into_xof` needs
  `IntoXof`.
- **`finalize` fills whatever buffer it gets.** Give it 32 bytes for a 256-bit digest. A shorter one gets the beginning
  of the digest, except with `Kmac`, `TupleHash` and `ParallelHash`, where another length gives other bytes.
- **`update` on a `TupleHash` adds one string to the list**, also an empty one. On all others only the bytes matter, and
  not how they are cut.
- **Don't call `update` after `squeeze`.** No standard defines it, and the contracts say nothing.
- `ParallelHash::v128(custom, block_size)` needs a proof that `block_size` isn't 0.
- `KangarooTwelve` and `keccakp` are missing.

## Prove with it

`Rattle.tiny_keccak.specs` has the definitions. `n` is the length of the output in bytes, and `c` is the capacity in
bits: 256 for the functions called 128, and 512 for those called 256.

| Word | Meaning |
|:--|:--|
| `keccak256 message`, `sha3_256 message` and so on | The digest, as a list of bytes |
| `shake128 message n`, `shake256 message n` | The output |
| `keccak c message suffix n` | KECCAK[c], with the bits `suffix` after the message |
| `cshake c message n name custom`, `kmac c key message n custom` | As in SP 800-185, and `kmac_xof` after `into_xof` |
| `tuple_hash c strings n custom` | For a list of strings, and `tuple_hash_xof` |
| `parallel_hash c message b n custom` | With blocks of `b` bytes. The contracts say `parallel_hash_counted`, which `counted-is` in `specs.Lemmas` turns into this |
| `keccak_f state` | The permutation of 25 lanes |

So a function that hashes some pieces has a contract such as this one:

```rattle
ghost { from Rattle.tiny_keccak.specs use keccak256 as keccak256_of };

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

The standard library's own tactic proves it, with this in `proofs/Lib.antt`:

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

A contract sees a hasher by its trait's ghosts. `Absorbing v message hasher` says that it has taken `message`, and
`Squeezing v message given hasher` that it has then given the bytes `given`. The variant `v` is the capacity for
`Keccak`, `Sha3` and `Shake`, and a tuple such as `(256, custom)` for the others. If the tactic leaves a goal open,
chain the calls by hand as [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) does for `TupleHash`.

Nothing here gives `a ≡ b` from `keccak256 a ≡ keccak256 b`, and it can't be proved, since there are more messages than
digests. A contract that needs it has to take it as a hypothesis, or name the messages and not their digests.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
