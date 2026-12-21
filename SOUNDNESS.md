# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`Keccak`, `Sha3` and `Shake` give the outputs of KECCAK[c] in FIPS 202**, as
[`Fips.antt`](tiny_keccak/specs/Fips.antt) writes it down, with the capacity and the suffix bits of each function. This
holds for every message of whole bytes, every way to cut it into pieces, every output length, and every way to ask for
the output in pieces. `keccak256` gives the same as `Keccak::v256()` with 32 bytes. `keccakf` is the permutation.

**`CShake`, `Kmac`, `TupleHash` and `ParallelHash` give the outputs of NIST SP 800-185**, as
[`Sp800_185.antt`](tiny_keccak/specs/Sp800_185.antt) writes them down, for every key, function name, customization string
and block size above 0, and also after `into_xof`.

- `ParallelHash` counts blocks modulo 2^128, and its contract says so. `counted-is` and `counted-xof-is` in
  [`Lemmas.antt`](tiny_keccak/specs/Lemmas.antt) show that this is the standard's function for every message below 2^128
  bytes.
- The definition computes the digits of `left_encode` and `right_encode`. The same file proves the standard's own words
  about them: they are bytes, their value is the number, and there are no more of them than needed.
- With no name and no customization string, cSHAKE is SHAKE (`cshake-is_shake`).

The contracts of the methods are in [`traits.rt`](tiny_keccak/src/traits.rt), and each type says what they mean for it.

**The functions never panic, and always end.** `ParallelHash::v128` and `v256` ask for a block size above 0.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is Keccak secure? | An assumption. The proofs are about the standards and not about security |
| Does the time depend on the message or the key? | Nothing is claimed. The source has no branch or table that depends on the bytes, but no proof covers that, and rustc can add branches that the source lacks |
| Does anything of a message or a key stay in memory? | Yes, it may. Nothing is overwritten when a hasher goes away, and hashers are copied |
| What does `update` do after `squeeze`? | No standard defines it, and the contracts say nothing. 2,574 cases give what the Rust crate gives |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 25,740 cases give the same results. The contracts say nothing of the crate, and [in one case](README.md#where-the-rust-crate-differs-from-the-standard) it differs on purpose |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions of the two standards.** They are about 300 lines with comments, and have the section numbers. If
  they copied a standard wrongly, the code would compute something else, and the proofs would hold. Against that, the
  proof checker computes known outputs from the first, in [`Vectors.antt`](tiny_keccak/proofs/Vectors.antt), and
  examples of the encodings from the second, in [`Checks.antt`](tiny_keccak/proofs/Checks.antt). It runs none of NIST's
  samples for cSHAKE, KMAC, TupleHash or ParallelHash. Those only the test program checks, with the code.
- **The steps of the permutation.** The definition writes them on lanes of 64 bits, and
  [`Bits.antt`](tiny_keccak/proofs/Bits.antt) proves that they are the standard's steps on single bits.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
