# trit-algebra

Balanced ternary as **one algebra**: the digit, exact integers, dense
packing, lattice logic, Z₃ polynomials and a trit trie — the core that
87 narrow ternary crates were each re-deriving a slice of
(SuperInstance synergy-brainstorming, COMBINATIONS #6). Applications
(voting, scheduling, bloom filters, attention…) are examples or
downstream crates built on these shared types, not new re-derivations.
Originals stay published and undeleted; this crate earns its place by
parity tests against their documented numbers.

```toml
[dependencies]
trit-algebra = "0.1"
```

```rust
use trit_algebra::*;

// Z3 arithmetic: (+1) + (+1) = -1
assert_eq!(Trit::Pos + Trit::Pos, Trit::Neg);

// Exact balanced-ternary integers, no float, negation is digitwise
let five = BalancedInt::from_i128(5);
assert_eq!(five.to_string(), "+--");        // 9 - 3 - 1
assert_eq!((-five).to_string(), "-++");

// Dense packing: 5 trits per byte (3^5 = 243 <= 256), 1.6 bits/trit
let v = vec![Trit::Pos; 1000];
assert_eq!(pack5(&v).len(), 200);           // 2-bit packing would take 250
```

## What's inside

| Piece | What it is |
|---|---|
| `Trit` | {−1,0,+1}: Z₃ add/sub/mul/inv, Kleene AND/OR/NOT, Łukasiewicz implication, lattice meet/join, full adder, consensus-of-3 |
| `BalancedInt` | Arbitrary-precision exact integers: add/sub/mul/neg/cmp/shift-by-3ᵏ, parse/print (`+0-`), `div_rem_small`, checked `to_i128` |
| `pack5`/`unpack5` | 5 trits/byte; bytes ≥ 243 rejected, never aliased |
| `TritVec` | Z₃ dot, exact dot, Manhattan/Hamming, pointwise meet/join/consensus, entropy |
| `poly_eval_z3`, `convolve_z3`, `det3_z3` | The silo-core seed surface |
| `TritTrie` | Map keyed by trit sequences, longest-prefix match — the data-structure slice |

## Uniqueness check (crates.io, searched 2026-12-27)

Searched `ternary`, `balanced ternary`, `trit`. What exists:
`balanced-ternary` 3.1.0 (arithmetic + compact storage + three-valued
logic, no_std — the closest neighbour), `trit-core` 0.11.0 (Kleene/
Łukasiewicz/Bochvar semantics + AST/parser — hence this crate is not
named trit-core), `ternary` 0.1.3 (Kleene logic in the type system),
`trit-vsa` 0.3.0 (bitsliced VSA), `ternary-types`/`silo-core` (our own
fleet seed), plus ~84 narrow `ternary-*` application crates.

Why this is different: it is purpose-first reinvention, not another
application. One shared `Trit`/`BalancedInt`/`TritVec` type set that
simultaneously carries (a) exact arbitrary-precision balanced-ternary
integers with digitwise negation and checked conversion, (b) 5-trit/byte
packing with invalid-byte rejection, (c) lattice + two implication
semantics, (d) Z₃ polynomial/convolution/determinant, and (e) a trit
trie — with parity tests pinning the documented behaviour of
`silo-core` (dot = Neutral, Manhattan = 2, entropy example = 1.5 bits)
and `ternary-types` (P+P = N, v·v = N). If you only need arithmetic,
`balanced-ternary` is a fine, more mature choice; if you need the shared
algebra applications compose over, that's this.

## Proving ground

`cargo run --example proving_ground --release` — deterministic checksum,
identical on ProArt (x86_64) and Thor (aarch64): see CHANGELOG / release
notes for the recorded value. CI: fmt + clippy `-D warnings` + tests.

## Honest limitations

- `BalancedInt` multiplication is schoolbook O(n·m); no Karatsuba/FFT,
  no general division (only `div_rem_small`), no `std::ops` by-value
  impls beyond negation (use references: `&a + &b`).
- Not `no_std` yet (uses `Vec`); `Trit` itself is allocation-free.
- Entropy is the one float in the crate, and it's a statistic, not
  arithmetic.
- Tonight's slice is core + data-structure parity; ML/consensus/scheduling
  families of the 87 remain downstream applications until their parity
  tests land.

MIT. Zero dependencies, no `unsafe`.
