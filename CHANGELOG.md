# Changelog

## 0.1.1 — 2026-12-27

First crates.io release (0.1.0 existed only in the repository; the
registry had no `trit-algebra`, so the README install snippet did not
resolve). Textbook README per the synergy-brainstorming README STANDARD
(thesis, why/negative space, theory with stated theorems, worked
examples, API guide, limitations, interconnections, references); every
Rust block in the README is a doctest via
`#![doc = include_str!("../README.md")]`.

Code: no `unwrap`/`expect` in library paths
(`#![warn(clippy::unwrap_used, clippy::expect_used)]`); `checked_*`
forms of every `TritVec` binary operation returning `None` on length
mismatch, with the panicking forms documented as panicking;
`TritError::InsufficientPackedBytes` replaces the misleading `Empty`
error `unpack5` returned for too few bytes; `longest_prefix_match`
semantics stated exactly (the shared prefix need not be a stored key);
`examples/basic.rs` added; `examples/application_vote.rs` corrected to
the 15 voters its comment claimed (it previously built 5). Invariant
tests (`tests/invariants.rs`) pin each README theorem: Z₃ field and
lattice laws, Łukasiewicz table, full adder, and median exhaustively;
balanced-ternary uniqueness/range over all 81 four-trit patterns;
pack5 bijection over all 243 patterns; convolution as polynomial
multiplication over all 27×27 coefficient triples; determinant against
the permutation definition. Proving checksum unchanged:
5946851b5d11b02f.

## 0.1.0 — 2026-12-27

Repository release (not published to crates.io): Trit/Z3, exact
BalancedInt, pack5 (5 trits/byte), TritVec, Z3 poly/convolve/det3,
TritTrie. Parity vs silo-core/ternary-types documented numbers. Proving
checksum 5946851b5d11b02f, identical on ProArt (x86_64) and Thor
(aarch64).
