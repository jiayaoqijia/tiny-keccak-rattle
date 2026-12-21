# Security

**Don't use this in production.** It is a research project, nobody has audited it, and only the newest commit on `main`
gets fixes. In particular, **don't use `Kmac` with a real key**: nothing here is claimed about timing, and the key's
traces stay in memory.

## Report a bug

Please report security bugs [privately on
GitHub](https://github.com/jiayaoqijia/tiny-keccak-rattle/security/advisories/new), and not in a public issue. Say which
commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract, or an output that FIPS 202 or SP 800-185 doesn't give.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- The proofs say nothing about time, memory use or timing attacks. The compiler behind Rattle, rustc, can add branches
  that the source lacks.
- Bytes of the message or of a key stay in memory after a hasher goes away.
- The contracts say nothing about `update` after `squeeze`.
- `Kmac` and `CShake` differ from the Rust crate where the crate differs from the standard. The
  [README](README.md#where-the-rust-crate-differs-from-the-standard) says where.
- A program can end because it has no stack or heap left.

[RustSec](https://rustsec.org) lists no advisory for the Rust crate `tiny-keccak` (looked up on 2026-12-21).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
