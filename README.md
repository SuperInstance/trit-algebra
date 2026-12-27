# trit-algebra

**Balanced ternary as one algebra: the digit, exact integers, dense
packing, lattice logic, Z₃ polynomials, and a trit trie, over one shared
set of types.**

```toml
[dependencies]
trit-algebra = "0.1"
```

```rust
use trit_algebra::*;

// Z3 arithmetic: (+1) + (+1) = 2 = -1 (mod 3).
assert_eq!(Trit::Pos + Trit::Pos, Trit::Neg);

// Exact balanced-ternary integers: 5 = 9 - 3 - 1, negation digitwise.
let five = BalancedInt::from_i128(5);
assert_eq!(five.to_string(), "+--");
assert_eq!((-five).to_string(), "-++");

// Dense packing: 5 trits per byte (3^5 = 243 <= 256), 1.6 bits/trit.
let v = vec![Trit::Pos; 1000];
assert_eq!(pack5(&v).len(), 200); // 2-bit packing would take 250 bytes
```

Zero dependencies, no `unsafe` (`#![forbid(unsafe_code)]`), MIT.

## Why it exists

The question: **what is balanced ternary as a complete, shared algebra,
such that an application — voting, scheduling, a bloom filter, attention
weights — is an application of it rather than a re-derivation of it?**
The SuperInstance ternary family grew as dozens of narrow crates, each
re-defining its own trit type and re-proving the same tables
([synergy-brainstorming](https://github.com/SuperInstance/synergy-brainstorming)
`COMBINATIONS.md` #6). Types that are re-derived cannot compose: a vote
counted in one crate cannot be packed by another if the two disagree
about what a trit is. This crate is the shared core those applications
compose over — one `Trit`, one exact integer type, one vector type, one
packing format — with parity tests pinning the documented behaviour of
the originals it consolidates (`silo-core`, `ternary-types`).

The negative space, stated plainly:

- It is **not an application**. Voting, consensus protocols, scheduling,
  and ML families are downstream crates or `examples/` built on these
  types (see `examples/application_vote.rs`), not modules here.
- It is **not a general computer-algebra system**. Polynomials are over
  Z₃ only, determinants are 3×3 only, and integer division is by a small
  (`i64`) divisor only. See *Honest limitations*.
- It is **not the most mature balanced-ternary arithmetic crate**. If
  arithmetic and compact storage are all you need, `balanced-ternary`
  (below) is a fine, older choice. This crate's claim is the *shared
  algebra*: arithmetic, packing, two logic semantics, Z₃ polynomial
  algebra, and a keyed data structure over the same types.

Prior art, checked against the crates.io registry on 2026-12-27
(searches: `ternary`, `balanced ternary`, `trit`): `balanced-ternary`
3.1.0 (arithmetic, compact storage, three-valued logic, `no_std` — the
closest neighbour), `trit-core` 0.11.0 (Kleene/Łukasiewicz/Bochvar
semantics with an AST and parser — which is why this crate is not named
`trit-core`), `ternary` 0.1.3 (Kleene logic in the type system),
`trit-vsa` 0.3.0 (bitsliced vector-symbolic architecture), plus this
fleet's own `silo-core` 0.1.2 and `ternary-types` 0.3.2, whose
documented numbers are pinned by `tests/parity.rs`.

## Theory

Notation: a **trit** is an element of {−1, 0, +1}, written `Neg`,
`Zero`, `Pos` in code and `−`, `0`, `+` in digit strings. Z₃ is the
field of integers modulo 3.

### The digit: Z₃ as a field, and as a lattice

**Definition.** `Trit` arithmetic is arithmetic in Z₃, represented by
the *balanced residue*: each residue class mod 3 has exactly one
representative in {−1, 0, +1} (since −1 ≡ 2), and `Trit::from_mod3`
returns it. Addition, subtraction, and multiplication are the field
operations followed by reduction to the balanced residue, so
`(+1) + (+1) = −1` and `(−1) + (−1) = +1`.

**Theorem (field).** With these operations `Trit` is the field Z₃:
addition and multiplication are commutative and associative,
multiplication distributes over addition, `Zero` and `Pos` are the
identities, every element has an additive inverse (`-a`), and every
non-zero element has a multiplicative inverse — each is its own inverse,
since `(−1)·(−1) = +1`. *Proof:* the domain has three elements, so every
axiom is a finite check; `tests/invariants.rs` verifies all of them
exhaustively (27 triples, 9 pairs). ∎

The same three values carry a second, independent structure. Under the
order `Neg < Zero < Pos`, meet is `min` and join is `max`:

**Theorem (lattice).** ({−1, 0, +1}, min, max) is a distributive
lattice, and negation is an order-reversing involution of it, so De
Morgan's laws hold: `¬(a ∧ b) = ¬a ∨ ¬b` and `¬(a ∨ b) = ¬a ∧ ¬b`,
where `∧`/`∨`/`¬` are Kleene AND/OR/NOT (`and`, `or`, `kleene_not`).
*Proof:* exhaustive over the 9 pairs (27 triples for distributivity),
in `tests/invariants.rs`. ∎

Kleene logic reads `Zero` as "unknown": `Neg ∧ Zero = Neg` (false and
unknown is false), `Pos ∧ Zero = Zero`, `¬Zero = Zero`. Łukasiewicz
implication (`implies_lukasiewicz`) is the other classical three-valued
semantics: mapping {−1, 0, +1} to {0, ½, 1}, it is
`a → b = min(1, 1 − a + b)`. The full table, with rows `a` and columns
`b` in the order `Neg, Zero, Pos`:

| a → b | Neg | Zero | Pos |
|---|---|---|---|
| **Neg** | Pos | Pos | Pos |
| **Zero** | Zero | Pos | Pos |
| **Pos** | Neg | Zero | Pos |

The distinguishing entry is `Zero → Zero = Pos`: "unknown implies
unknown" is true for Łukasiewicz, where Kleene implication
`max(−a, b)` would give `Zero`. This crate implements the Łukasiewicz
form only; Kleene implication is one line from the lattice operations
(`(-a).or(b)`) and is deliberately not a separate API.

**Theorem (full adder).** For any `a, b, carry_in ∈ {−1, 0, +1}`,
`Trit::full_adder` returns `(sum, carry)` with
`a + b + carry_in = sum + 3·carry` as integers. *Proof:* the total lies
in −3..=3; the code splits it by magnitude, and the identity is checked
for all 27 triples in `tests/invariants.rs`. This is the digit-level
fact that makes balanced-ternary addition a local operation: a column
sum never needs a carry larger than one trit. ∎

`Trit::consensus3(a, b, c)` is the **median** of the three values: if
any value occurs at least twice it is the median (majority vote), and
if all three differ the median is `Zero`. It is not a plurality rule
with a tie-break; the all-different case returning `Zero` is the
definition, verified over all 27 triples.

### Exact integers: balanced ternary representation

**Definition.** A `BalancedInt` is a finite digit sequence
`d₀, d₁, …, dₙ₋₁` (little-endian in `digits_le()`) with value
`Σ dᵢ·3ⁱ`, normalised so the most significant digit is non-zero, except
zero itself, which is the single digit `[Zero]`. Digit strings print
most-significant first using `+`, `0`, `−` (so `+--` is 5); `parse`
also accepts `1` for `Pos` and `T`/`t` for `Neg`, the older ternary
convention (`10T` is 8). There is no sign prefix: the sign is the most
significant digit, because the representation is already signed.

**Theorem (unique representation, exact range).** Every integer has
exactly one normalised balanced-ternary representation, and the
integers representable with at most `n` trits are exactly
`[−(3ⁿ − 1)/2, (3ⁿ − 1)/2]`. *Proof sketch:* the extreme values are
`±Σᵢ<ₙ 3ⁱ = ±(3ⁿ − 1)/2` by the geometric series. Uniqueness is by
induction on `n`: the least significant digit is forced, because the
value mod 3 determines it (`d₀ ≡ value (mod 3)`, and {−1, 0, +1} meets
each residue once); subtract it, divide by 3, and recurse. The range
has `3ⁿ` integers and there are `3ⁿ` digit patterns, so the map is a
bijection onto the range. `tests/invariants.rs` checks the `n = 4`
case completely: all 81 patterns give the 81 distinct integers in
[−40, 40]. ∎

Three consequences do practical work:

- **Negation is digitwise** and length-preserving: `−x` always exists,
  `|−x| = |x|`, and there is no two's-complement asymmetry (no
  `i128::MIN` whose negation overflows). `to_i128` is checked and
  returns `None` on overflow; it never wraps.
- **Order is lexicographic from the top.** For normalised values of
  equal length and sign, the first differing digit from the top decides
  the order, because the most the lower digits can contribute is
  `Σᵢ<ₖ 2·3ⁱ = 3ᵏ − 1 < 3ᵏ`, one unit of the deciding place. `Ord`
  implements sign, then length, then digits top-down, and agrees with
  integer order on the tested sweep (see *Worked examples*).
- **Shifting is exact multiplication by a power of three.**
  `shift_trits(k)` appends `k` zero digits at the low end, so it
  multiplies by `3ᵏ` with no rounding at any size; `3⁹⁰` is a 91-trit
  value whose `to_i128()` is `None`, correctly.

Arithmetic is exact at every size — no floating point occurs anywhere
in `BalancedInt`. Addition and subtraction are O(n) column operations
with carry normalisation; multiplication (`mul_exact`, `&a * &b`) is
schoolbook, O(n·m) in the trit counts; `div_rem_small(d)` divides by a
non-zero `i64` in O(n), returning `(q, r)` with `x = q·d + r`,
`|r| < |d|`, and `r` carrying the dividend's sign or zero (truncating
division, as in Rust's `/` and `%`).

### Packing: five trits per byte

**Theorem (packing bijection).** `pack5` encodes each group of five
trits as one byte, `Σ (dᵢ + 1)·3ⁱ` for `i = 0..5` (first trit least
significant, `Neg`/`Zero`/`Pos` as base-3 digits 0/1/2), and this is a
bijection between five-trit patterns and the byte values 0..=242.
*Proof:* `3⁵ = 243`, and base-3 expansion is unique. Bytes 243..=255
are therefore not encodings of anything, and `unpack5` rejects them
with `TritError::InvalidPackedByte` rather than aliasing them onto a
pattern. All 243 patterns roundtrip in `tests/invariants.rs`. ∎

The density is 8/5 = **1.6 bits per trit**, against the information
content of a trit, `log₂3 ≈ 1.585` bits: packing wastes about
0.015 bits per trit (0.075 bits per byte), where the common 2-bit
scheme wastes 0.415 bits per trit. Concretely, 1000 trits pack to 200
bytes instead of 250. The price of the format is that the byte string
does not record its own length: `unpack5(bytes, len)` needs the true
trit count, reads only the first `ceil(len/5)` bytes (trailing bytes
are ignored, valid or not), and reports too few bytes as
`TritError::InsufficientPackedBytes`. The unused high digits of a final
partial byte are written as the digit 0 and are not validated on read.

### Vectors, polynomials, determinants over Z₃

`TritVec` is a vector over Z₃ with two dot products, because both
questions occur: `dot_int` is the exact integer `Σ aᵢbᵢ` (bounded by
the length in magnitude), and `dot_z3` is that sum reduced mod 3 to a
balanced residue. They differ: for `v = [+, −, 0]`, `v·v` is exactly 2
and `Neg` in Z₃, since 2 ≡ −1. `manhattan` is `Σ |aᵢ − bᵢ|` (each
coordinate contributes 0, 1, or 2), `hamming` counts differing
coordinates, `meet`/`join`/`add_z3`/`neg` are pointwise, and
`consensus3` is the per-coordinate median. Every binary operation has a
`checked_*` form returning `None` on length mismatch; the plain form
panics on mismatch, and says so in its rustdoc. `entropy_bits` is the
Shannon entropy `−Σ pₜ log₂ pₜ` of the value distribution, in
`[0, log₂3]`; the empty vector is defined to have entropy 0. It is the
one floating-point result in the crate, and it is a statistic, not
arithmetic.

`poly_eval_z3` evaluates a polynomial over Z₃ by Horner's rule
(coefficients little-endian; the empty polynomial is `Zero`), and
`convolve_z3` is polynomial multiplication in Z₃\[x\]:

**Theorem.** `poly_eval_z3(convolve_z3(a, b), x)` equals
`poly_eval_z3(a, x) · poly_eval_z3(b, x)` in Z₃, for all `a`, `b`,
`x`. *Proof:* both sides are the same double sum reduced mod 3; the
test checks all 27×27 coefficient triples at all three points. ∎

Over a finite field a polynomial is not determined by its values:
`x³ − x` vanishes at every point of Z₃ (Fermat's little theorem), and
the test suite pins that too, because code that assumes otherwise is a
real failure mode in Z₃ polynomial work. `det3_z3` is the determinant
of a 3×3 trit matrix by the cofactor formula over the integers, reduced
mod 3 once at the end; it agrees with the permutation definition, a row
swap negates it, and duplicate rows make it `Zero` (all tested).

### The trit trie

`TritTrie<V>` is a map keyed by trit sequences: each node branches
three ways (`Neg`/`Zero`/`Pos`), so `get`, `contains`, and
`longest_prefix_match` cost O(key length), independent of how many keys
are stored, and `insert` is O(key length) with a constant factor of two
traversals. The empty key is a valid key, stored at the root.
`longest_prefix_match(key)` returns the length of the longest prefix of
`key` shared with at least one stored key — which need not itself be a
stored key: with only `[+, −, +]` inserted, the query `[+, −]` returns
2 while `get(&[+, −])` is `None`. There is no deletion and no iteration,
and nodes are never pruned, so memory is O(total key length) nodes in
the worst case, each holding three child pointers and an optional value.

## Worked examples

By hand: `5 = 9 − 3 − 1` is `+--`, and `4 = 3 + 1` is `++`. Adding
them gives `+-- + ++ = +00 = 9`. The five trits `[+, −, 0, +, +]` pack
to the byte `2 + 0·3 + 1·9 + 2·27 + 2·81 = 227`. Both facts are
executable:

```rust
use trit_algebra::*;

let five = BalancedInt::parse("+--").expect("valid digits");
let four = BalancedInt::parse("++").expect("valid digits");
assert_eq!((&five + &four).to_string(), "+00"); // 9
assert_eq!(pack5(&[Trit::Pos, Trit::Neg, Trit::Zero, Trit::Pos, Trit::Pos]), [227]);
assert_eq!(unpack5(&[227], 5).expect("valid byte"),
           [Trit::Pos, Trit::Neg, Trit::Zero, Trit::Pos, Trit::Pos]);
assert_eq!(unpack5(&[243], 5), Err(TritError::InvalidPackedByte(243)));
```

A small application, complete: 15 voters (8 for, 4 against, 3
abstaining) pack into 3 bytes, and the exact tally is the dot product
with the all-ones vector. This is `examples/application_vote.rs`,
assertions included:

```rust
use trit_algebra::*;

let mut votes = vec![Trit::Pos; 8];
votes.extend([Trit::Neg; 4]);
votes.extend([Trit::Zero; 3]);
let votes = TritVec(votes);
assert_eq!(votes.pack().len(), 3);
assert_eq!(unpack5(&votes.pack(), votes.len()).expect("valid packing"), votes.0);
let tally = votes.dot_int(&TritVec::new(&[Trit::Pos; 15]));
assert_eq!(BalancedInt::from_i128(tally as i128).to_string(), "++"); // +4
```

Measured numbers, with their provenance:

- **Proving ground** (`cargo run --example proving_ground --release`):
  an exact-arithmetic sweep over `i = −1000..=1000`, a packing roundtrip
  over a deterministic 100,000-trit stream (100,000 trits → 20,000
  bytes), and a trie of 5,000 keys produce the FNV-1a checksum
  `5946851b5d11b02f`, recorded identically on ProArt (x86_64) and Thor
  (aarch64) on 2026-12-27. The checksum is architecture-independent by
  construction — every operation feeding it is exact integer arithmetic
  — and equality across the two devices is the check.
- **Parity** (`tests/parity.rs`): `silo-core`'s documented example
  (`a = [+, −, 0]`, `b = [+, +, 0]`: Z₃ dot `Zero`, Manhattan distance
  2, entropy of `[+, −, 0, +]` exactly 1.5 bits) and `ternary-types`'
  documented arithmetic (`Pos + Pos = Neg`, `v·v = Neg` for
  `v = [+, −, 0]`) reproduce exactly.
- **Sweeps** (`tests/parity.rs`, `tests/invariants.rs`): `BalancedInt`
  agrees with `i128` arithmetic on every value in −500..=500 and at
  `3ᵏ − 1, 3ᵏ, 3ᵏ + 1` and their negations for `k < 30`, for addition,
  subtraction, multiplication, comparison, negation, and print/parse
  roundtrip; `div_rem_small` is exact for dividends in −200..=200
  against nine divisors including negatives; the field, lattice,
  implication, full-adder, and median laws are exhaustive over their
  finite domains, as stated in *Theory*.

## API guide

| Item | What it does | Failure mode |
|---|---|---|
| `Trit` (`Neg`/`Zero`/`Pos`) | The digit. `value`, `from_value`, `from_mod3`, `sign`, `to_char`/`from_char` | `from_value`/`from_char` return `Option` |
| `+`, `-`, `*`, `-a` on `Trit`; `add_z3`/`sub_z3`/`mul_z3`/`inv_z3` | Z₃ field arithmetic | `inv_z3(Zero)` is `None`; the operators are total |
| `and`/`or`/`kleene_not`, `implies_lukasiewicz`, `consensus3`, `full_adder` | Kleene lattice logic, Łukasiewicz implication, median, exact digit addition | Total |
| `BalancedInt` | Exact arbitrary-precision integer: `from_i128`/`to_i128`, `parse`/`Display`, `digits_le`, `len_trits`, `sign`, `abs`, `shift_trits` (×3ᵏ), `mul_exact`, `div_rem_small`, `Ord` | `to_i128` → `None` on overflow; `parse` → `Err(TritError)`; `div_rem_small(0)` → `None` |
| `&a + &b`, `&a - &b`, `&a * &b`, `-a` on `BalancedInt` | Exact arithmetic by reference (negation also by value) | Total |
| `pack5` / `unpack5` | 5 trits per byte and back | `unpack5` → `Err(InvalidPackedByte)` for bytes ≥ 243, `Err(InsufficientPackedBytes)` for too few bytes |
| `TritVec` | `dot_z3`, `dot_int`, `manhattan`, `hamming`, `meet`, `join`, `add_z3`, `neg`, `consensus3`, `entropy_bits`, `pack` | Plain forms panic on length mismatch; `checked_*` forms return `None` |
| `poly_eval_z3`, `convolve_z3`, `det3_z3` | Z₃ polynomial evaluation, multiplication, 3×3 determinant | Total; empty convolution is empty |
| `TritTrie<V>` | Map keyed by trit sequences: `insert` (returns previous value), `get`, `contains`, `len`, `longest_prefix_match` | Total; missing keys are `None`/`false` |
| `TritError` | `InvalidPackedByte`, `InvalidDigit`, `Empty`, `Overflow`, `InsufficientPackedBytes`; implements `std::error::Error` | — |

Composition is the point of the shared types: a `TritVec` packs with
`pack5` and unpacks back to the same vector; a `BalancedInt`'s
`digits_le()` is a valid `TritTrie` key (the proving ground keys a trie
exactly that way); a tally computed by `dot_int` converts to a
`BalancedInt` for exact display. `examples/basic.rs` is the smallest
working use; every Rust block in this README runs as a doctest
(`#![doc = include_str!("../README.md")]` in `src/lib.rs`), so the
examples cannot drift from the API.

## Honest limitations

- `BalancedInt` multiplication is schoolbook O(n·m) in trit counts.
  There is no Karatsuba or FFT multiplication, and no general division:
  `div_rem_small` by an `i64` is the only division. Arithmetic
  operators take references (`&a + &b`); only negation is implemented
  by value as well.
- The crate is not `no_std`: `BalancedInt`, `TritVec`, and `TritTrie`
  allocate (`Vec`, `Box`), and `TritError` implements
  `std::error::Error`. `Trit` itself is a copyable, allocation-free
  enum.
- `TritVec::dot_int` returns `i64`; the result is bounded by the vector
  length, so it cannot overflow for a vector that fits in memory, but
  there is no arbitrary-precision dot product. `Trit::from_mod3` takes
  an `i64`.
- Polynomials are over Z₃ with `Trit` coefficients only, and the
  determinant is 3×3 only. There is no matrix type.
- `TritTrie` has no deletion, no iteration, and no node pruning; each
  node carries three child pointers whether or not they are used, so
  sparse key sets pay for empty branches.
- `unpack5` ignores trailing bytes and does not validate the unused
  high digits of the final byte; a caller who must reject either checks
  `bytes.len() == (len + 4) / 5` and the padding itself.
- `entropy_bits` is `f64`. It is a statistic over the value
  distribution, and its last bits are platform floating-point, unlike
  every other result in the crate.

## Interconnections

This crate is combination #6 in
[synergy-brainstorming](https://github.com/SuperInstance/synergy-brainstorming)
(`COMBINATIONS.md`), the map of which narrow families consolidate into
shared cores; its dated build note is
`NOTES/2026-12-27-trit-algebra.md` there. The handoffs are concrete:
`silo-core` and `ternary-types` are the originals whose documented
numbers `tests/parity.rs` pins, and the ternary application family
(voting, scheduling, consensus, bloom filters, attention) is the
downstream that consumes `Trit`/`TritVec`/`pack5` instead of
re-deriving them — `examples/application_vote.rs` is the pattern in
miniature. Originals stay published and undeleted; this crate earns its
place by parity, not by replacement.

## References

- D. E. Knuth, *The Art of Computer Programming*, Vol. 2:
  *Seminumerical Algorithms*, §4.1 — balanced ternary and other
  positional systems, including the symmetric range and digitwise
  negation.
- S. C. Kleene, *Introduction to Metamathematics* (1952), §64 — the
  three-valued logic whose AND/OR/NOT are `min`/`max`/negation here.
- J. Łukasiewicz, "On three-valued logic" (1920) — the implication
  `min(1, 1 − a + b)` implemented as `implies_lukasiewicz`.
- C. E. Shannon, "A Mathematical Theory of Communication", *Bell System
  Technical Journal* 27 (1948) — entropy in bits, `entropy_bits`.
- `silo-core` 0.1.2 and `ternary-types` 0.3.2 (SuperInstance, crates.io)
  — the originals whose documented examples `tests/parity.rs`
  reproduces; `balanced-ternary` 3.1.0, `trit-core` 0.11.0, `ternary`
  0.1.3, `trit-vsa` 0.3.0 (crates.io, versions checked 2026-12-27) —
  the neighbouring crates named in *Why it exists*.

MIT. Zero dependencies, no `unsafe`.
