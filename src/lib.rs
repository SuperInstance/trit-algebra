//! # trit-algebra
//!
//! Balanced ternary as **one algebra**, not 87 applications each re-deriving it.
//!
//! The unasked question behind the SuperInstance ternary fleet
//! (84 `ternary-*` crates + `silo-core`, see
//! `SuperInstance/synergy-brainstorming` COMBINATIONS #6) is: what is Z₃ as a
//! complete arithmetic/geometry, such that each application is an application
//! rather than a re-derivation? This crate is that core slice:
//!
//! * [`Trit`] — the digit {−1, 0, +1} with Z₃ arithmetic, Kleene logic and
//!   lattice meet/join (negation is the symmetry: `−(−1) = +1`).
//! * [`BalancedInt`] — exact arbitrary-precision balanced-ternary integers.
//!   No floating point anywhere in the integer path; negation is digitwise.
//! * [`pack5`]/[`unpack5`] — dense packing, **5 trits per byte** (3⁵ = 243 ≤ 256),
//!   1.6 bits/trit vs the 2 bits/trit of the usual 2-bit scheme.
//! * [`TritVec`] — vectors over Z₃: dot, distances, pointwise lattice ops,
//!   consensus, entropy.
//! * Polynomials, convolution and 3×3 determinants over Z₃ (the `silo-core`
//!   seed surface), and [`TritTrie`], the data-structure parity slice:
//!   a map keyed by trit sequences.
//!
//! Applications (btree, bloom filter, consensus, scheduling, attention, …)
//! belong in `examples/` or downstream crates, built on these types.
//! Originals are never deleted; this crate earns its place by parity tests
//! against their documented numbers (see `tests/parity.rs`).
//!
//! Zero dependencies, no `unsafe`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
// Matrix/column code indexes by design; iterator rewrites obscure it.
#![allow(clippy::needless_range_loop)]

use core::cmp::Ordering;
use core::fmt;
use core::ops::{Add, Mul, Neg, Sub};

/// One balanced-ternary digit: −1, 0 or +1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Trit {
    /// −1
    Neg = -1,
    /// 0
    Zero = 0,
    /// +1
    Pos = 1,
}

impl Trit {
    /// All three trits, in order.
    pub const ALL: [Trit; 3] = [Trit::Neg, Trit::Zero, Trit::Pos];

    /// The integer value −1, 0 or +1.
    pub const fn value(self) -> i8 {
        self as i8
    }

    /// Trit from −1/0/+1; `None` otherwise.
    pub const fn from_value(v: i8) -> Option<Trit> {
        match v {
            -1 => Some(Trit::Neg),
            0 => Some(Trit::Zero),
            1 => Some(Trit::Pos),
            _ => None,
        }
    }

    /// Reduce any integer mod 3 into {−1, 0, +1} (balanced residue).
    pub fn from_mod3(v: i64) -> Trit {
        match v.rem_euclid(3) {
            0 => Trit::Zero,
            1 => Trit::Pos,
            _ => Trit::Neg, // 2 ≡ −1
        }
    }

    /// Sign of an integer as a trit.
    pub fn sign(v: i64) -> Trit {
        match v.cmp(&0) {
            Ordering::Less => Trit::Neg,
            Ordering::Equal => Trit::Zero,
            Ordering::Greater => Trit::Pos,
        }
    }

    /// Z₃ addition: (+1)+(+1) = −1, (−1)+(−1) = +1.
    pub fn add_z3(self, other: Trit) -> Trit {
        Trit::from_mod3(self.value() as i64 + other.value() as i64)
    }

    /// Z₃ subtraction.
    pub fn sub_z3(self, other: Trit) -> Trit {
        Trit::from_mod3(self.value() as i64 - other.value() as i64)
    }

    /// Z₃ multiplication (ordinary product, already in {−1,0,+1}).
    pub fn mul_z3(self, other: Trit) -> Trit {
        // SAFETY of unwrap: product of two values in {-1,0,1} is in {-1,0,1}.
        Trit::from_value(self.value() * other.value()).unwrap_or(Trit::Zero)
    }

    /// Multiplicative inverse in Z₃∖{0}: each non-zero trit is self-inverse.
    pub fn inv_z3(self) -> Option<Trit> {
        match self {
            Trit::Zero => None,
            t => Some(t),
        }
    }

    /// Kleene AND = lattice meet = min.
    pub fn and(self, other: Trit) -> Trit {
        self.min(other)
    }

    /// Kleene OR = lattice join = max.
    pub fn or(self, other: Trit) -> Trit {
        self.max(other)
    }

    /// Kleene NOT = negation.
    pub fn kleene_not(self) -> Trit {
        -self
    }

    /// Łukasiewicz implication: min(1, 1 − a + b) on {−1,0,+1} scaled —
    /// here: `max(−a, b)` is Kleene; Łukasiewicz gives Zero→Zero = Pos.
    pub fn implies_lukasiewicz(self, other: Trit) -> Trit {
        let v = 1 - self.value() as i64 + other.value() as i64;
        if v >= 1 {
            Trit::Pos
        } else if v <= -1 {
            Trit::Neg
        } else {
            Trit::Zero
        }
    }

    /// Majority/consensus of three trits (median); ties are impossible with 3.
    pub fn consensus3(a: Trit, b: Trit, c: Trit) -> Trit {
        let mut v = [a, b, c];
        v.sort();
        v[1]
    }

    /// Full adder: sum and carry trits of a+b+carry_in, exact integers.
    /// `a+b+cin = sum + 3·carry`, each in {−1,0,+1} (carry_in ∈ {−1,0,+1}
    /// keeps the total in −3..=3, always representable).
    pub fn full_adder(a: Trit, b: Trit, carry_in: Trit) -> (Trit, Trit) {
        let total = a.value() as i64 + b.value() as i64 + carry_in.value() as i64;
        // Balanced split: total = sum + 3*carry, sum in {-1,0,1}.
        let carry = match total {
            -3 | -2 => Trit::Neg,
            2 | 3 => Trit::Pos,
            _ => Trit::Zero,
        };
        let sum = Trit::from_mod3(total);
        debug_assert_eq!(total, sum.value() as i64 + 3 * carry.value() as i64);
        (sum, carry)
    }

    /// Character form: `-`, `0`, `+`.
    pub fn to_char(self) -> char {
        match self {
            Trit::Neg => '-',
            Trit::Zero => '0',
            Trit::Pos => '+',
        }
    }

    /// Parse `-`/`T`/`−` as Neg, `0` as Zero, `+`/`1` as Pos.
    pub fn from_char(c: char) -> Option<Trit> {
        match c {
            '-' | 'T' | 't' | '−' => Some(Trit::Neg),
            '0' => Some(Trit::Zero),
            '+' | '1' => Some(Trit::Pos),
            _ => None,
        }
    }
}

impl Add for Trit {
    type Output = Trit;
    fn add(self, rhs: Trit) -> Trit {
        self.add_z3(rhs)
    }
}
impl Sub for Trit {
    type Output = Trit;
    fn sub(self, rhs: Trit) -> Trit {
        self.sub_z3(rhs)
    }
}
impl Mul for Trit {
    type Output = Trit;
    fn mul(self, rhs: Trit) -> Trit {
        self.mul_z3(rhs)
    }
}
impl Neg for Trit {
    type Output = Trit;
    fn neg(self) -> Trit {
        match self {
            Trit::Neg => Trit::Pos,
            Trit::Zero => Trit::Zero,
            Trit::Pos => Trit::Neg,
        }
    }
}
impl fmt::Display for Trit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_char())
    }
}
impl From<Trit> for i8 {
    fn from(t: Trit) -> i8 {
        t.value()
    }
}

/// Errors from packing / parsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TritError {
    /// A packed byte ≥ 243 cannot encode 5 trits.
    InvalidPackedByte(u8),
    /// A character that is not a trit digit.
    InvalidDigit(char),
    /// Empty digit string.
    Empty,
    /// Value does not fit the target integer type.
    Overflow,
}
impl fmt::Display for TritError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TritError::InvalidPackedByte(b) => write!(f, "byte {b} >= 243 cannot pack 5 trits"),
            TritError::InvalidDigit(c) => write!(f, "invalid trit digit {c:?}"),
            TritError::Empty => write!(f, "empty trit string"),
            TritError::Overflow => write!(f, "overflow"),
        }
    }
}
impl std::error::Error for TritError {}

// ---------------------------------------------------------------- packing

/// Pack trits 5 per byte (base-3, little-endian within the byte).
/// The final partial group is zero-padded; [`unpack5`] needs the true length.
pub fn pack5(trits: &[Trit]) -> Vec<u8> {
    trits
        .chunks(5)
        .map(|chunk| {
            let mut acc: u16 = 0;
            let mut place: u16 = 1;
            for t in chunk {
                acc += (t.value() as i16 + 1) as u16 * place; // digit 0,1,2
                place *= 3;
            }
            acc as u8 // max 242
        })
        .collect()
}

/// Unpack `len` trits from [`pack5`] bytes. Bytes ≥ 243 are rejected —
/// they are not valid encodings, and silently accepting them would alias.
pub fn unpack5(bytes: &[u8], len: usize) -> Result<Vec<Trit>, TritError> {
    let mut out = Vec::with_capacity(len);
    for &b in bytes {
        if b >= 243 {
            return Err(TritError::InvalidPackedByte(b));
        }
        let mut v = b as u16;
        for _ in 0..5 {
            if out.len() >= len {
                break;
            }
            out.push(match v % 3 {
                0 => Trit::Neg,
                1 => Trit::Zero,
                _ => Trit::Pos,
            });
            v /= 3;
        }
        if out.len() >= len {
            break;
        }
    }
    if out.len() < len {
        return Err(TritError::Empty);
    }
    Ok(out)
}

// ------------------------------------------------------------ BalancedInt

/// Exact arbitrary-precision balanced-ternary integer.
///
/// Digits are little-endian, normalized (most-significant digit non-zero,
/// except zero itself = `[Zero]`). Negation is digitwise — there is no
/// two's-complement asymmetry: `−x` always exists and `|−x| = |x|`.
/// No floating point is used anywhere in this type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BalancedInt {
    digits: Vec<Trit>, // little-endian, normalized
}

impl BalancedInt {
    /// Zero.
    pub fn zero() -> Self {
        BalancedInt {
            digits: vec![Trit::Zero],
        }
    }
    /// One.
    pub fn one() -> Self {
        BalancedInt {
            digits: vec![Trit::Pos],
        }
    }

    fn normalized(mut digits: Vec<Trit>) -> Self {
        while digits.len() > 1 && *digits.last().unwrap() == Trit::Zero {
            digits.pop();
        }
        if digits.is_empty() {
            digits.push(Trit::Zero);
        }
        BalancedInt { digits }
    }

    /// From little-endian digits (normalized for you).
    pub fn from_digits_le(digits: &[Trit]) -> Self {
        Self::normalized(digits.to_vec())
    }

    /// Little-endian digits.
    pub fn digits_le(&self) -> &[Trit] {
        &self.digits
    }

    /// Number of trits (1 for zero).
    pub fn len_trits(&self) -> usize {
        self.digits.len()
    }

    /// Is zero?
    pub fn is_zero(&self) -> bool {
        self.digits.len() == 1 && self.digits[0] == Trit::Zero
    }

    /// Sign as a trit.
    pub fn sign(&self) -> Trit {
        *self.digits.last().unwrap()
    }

    /// From i128, exact.
    pub fn from_i128(mut v: i128) -> Self {
        if v == 0 {
            return Self::zero();
        }
        let mut digits = Vec::new();
        while v != 0 {
            let r = v.rem_euclid(3); // 0,1,2
            let (digit, carry) = match r {
                0 => (Trit::Zero, 0),
                1 => (Trit::Pos, 0),
                _ => (Trit::Neg, 1), // 2 ≡ −1 (mod 3), carry +1
            };
            digits.push(digit);
            v = v.div_euclid(3) + carry;
        }
        Self::normalized(digits)
    }

    /// To i128, `None` on overflow (checked, never wraps).
    pub fn to_i128(&self) -> Option<i128> {
        let mut acc: i128 = 0;
        for d in self.digits.iter().rev() {
            acc = acc.checked_mul(3)?.checked_add(d.value() as i128)?;
        }
        Some(acc)
    }

    /// Parse `+0-`, `10T`, … most-significant first. Optional leading `+`
    /// is a digit here, not a sign prefix — balanced ternary needs none.
    pub fn parse(s: &str) -> Result<Self, TritError> {
        if s.is_empty() {
            return Err(TritError::Empty);
        }
        let mut digits = Vec::with_capacity(s.len());
        for c in s.chars().rev() {
            digits.push(Trit::from_char(c).ok_or(TritError::InvalidDigit(c))?);
        }
        Ok(Self::normalized(digits))
    }

    /// Multiply by 3^k (append k zero trits at the low end).
    pub fn shift_trits(&self, k: usize) -> Self {
        if self.is_zero() {
            return Self::zero();
        }
        let mut d = vec![Trit::Zero; k];
        d.extend_from_slice(&self.digits);
        Self::normalized(d)
    }

    /// Absolute value.
    pub fn abs(&self) -> Self {
        if self.sign() == Trit::Neg {
            -self.clone()
        } else {
            self.clone()
        }
    }

    /// Exact product (schoolbook over trits, O(n·m)).
    pub fn mul_exact(&self, other: &BalancedInt) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        // Accumulate in i64 columns, then carry-normalize. Column sums are
        // bounded by min(n,m) in magnitude; i64 is ample for any real input.
        let mut cols = vec![0i64; self.digits.len() + other.digits.len() + 1];
        for (i, a) in self.digits.iter().enumerate() {
            for (j, b) in other.digits.iter().enumerate() {
                cols[i + j] += a.value() as i64 * b.value() as i64;
            }
        }
        Self::from_columns(&cols)
    }

    fn from_columns(cols: &[i64]) -> Self {
        let mut digits = Vec::with_capacity(cols.len() + 2);
        let mut carry: i64 = 0;
        for &c in cols {
            let total = c + carry;
            let digit = Trit::from_mod3(total);
            digits.push(digit);
            carry = (total - digit.value() as i64) / 3;
        }
        while carry != 0 {
            let digit = Trit::from_mod3(carry);
            digits.push(digit);
            carry = (carry - digit.value() as i64) / 3;
        }
        Self::normalized(digits)
    }

    /// Divide by a small non-zero integer: (quotient, remainder) with
    /// remainder having the dividend's sign or zero, |remainder| < |d|.
    /// Exact; `None` if `d == 0`.
    pub fn div_rem_small(&self, d: i64) -> Option<(BalancedInt, i64)> {
        if d == 0 {
            return None;
        }
        // Long division from the top trit, keeping a bounded remainder.
        let mut rem: i128 = 0;
        let mut q_digits_be: Vec<Trit> = Vec::new();
        // Work in magnitude, fix signs at the end.
        let neg = (self.sign() == Trit::Neg) != (d < 0);
        let mag = self.abs();
        let dd = (d as i128).abs();
        // Quotient digits in balanced ternary are not obtained digitwise
        // directly; accumulate quotient value columns instead: process
        // value = value*3 + digit, emit quotient via repeated subtraction
        // is O(n·d). Instead: convert quotient through columns using
        // standard base-3 long division on the *unbalanced* representation.
        // Unbalanced digits u_i ∈ {0,1,2} with same value: u = d+1 offset
        // trick needs correction; simpler: derive u via from_columns-free
        // conversion below.
        let unbalanced = mag.to_unbalanced_digits();
        let mut q_unbalanced: Vec<u8> = Vec::new();
        for &u in unbalanced.iter().rev() {
            rem = rem * 3 + u as i128;
            let q = rem / dd; // 0..=2 when dd>=1? rem < 3*dd before? rem<dd prev => rem*3+2 < 3dd+2, q<=3 possible if dd=1
            q_unbalanced.push(q as u8);
            rem -= q * dd;
        }
        // q_unbalanced digits may be 3 (only when dd==1); normalize columns.
        let cols: Vec<i64> = q_unbalanced.iter().rev().map(|&x| x as i64).collect();
        let mut q = Self::from_columns(&cols);
        if neg {
            q = -q;
        }
        let r = if self.sign() == Trit::Neg {
            -(rem as i64)
        } else {
            rem as i64
        };
        let _ = &mut q_digits_be;
        Some((q, r))
    }

    /// Unbalanced base-3 digits {0,1,2}, little-endian, same value.
    /// Only valid for non-negative values (callers use `abs()` first).
    fn to_unbalanced_digits(&self) -> Vec<u8> {
        debug_assert!(self.sign() != Trit::Neg);
        let cols: Vec<i64> = self.digits.iter().map(|d| d.value() as i64).collect();
        // Normalize columns into 0..=2 with carries.
        let mut out = Vec::new();
        let mut carry: i64 = 0;
        for c in cols {
            let total = c + carry;
            let digit = total.rem_euclid(3);
            out.push(digit as u8);
            carry = (total - digit) / 3;
        }
        while carry != 0 {
            let digit = carry.rem_euclid(3);
            out.push(digit as u8);
            carry = (carry - digit) / 3;
        }
        while out.len() > 1 && *out.last().unwrap() == 0 {
            out.pop();
        }
        out
    }
}

impl fmt::Display for BalancedInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for d in self.digits.iter().rev() {
            write!(f, "{}", d.to_char())?;
        }
        Ok(())
    }
}
impl Neg for BalancedInt {
    type Output = BalancedInt;
    fn neg(self) -> BalancedInt {
        BalancedInt::normalized(self.digits.iter().map(|d| -*d).collect())
    }
}
impl Neg for &BalancedInt {
    type Output = BalancedInt;
    fn neg(self) -> BalancedInt {
        BalancedInt::normalized(self.digits.iter().map(|d| -*d).collect())
    }
}
impl Add for &BalancedInt {
    type Output = BalancedInt;
    fn add(self, rhs: &BalancedInt) -> BalancedInt {
        let n = self.digits.len().max(rhs.digits.len());
        let mut cols = vec![0i64; n + 1];
        for i in 0..n {
            let a = self.digits.get(i).map(|d| d.value() as i64).unwrap_or(0);
            let b = rhs.digits.get(i).map(|d| d.value() as i64).unwrap_or(0);
            cols[i] = a + b;
        }
        BalancedInt::from_columns(&cols)
    }
}
impl Sub for &BalancedInt {
    type Output = BalancedInt;
    fn sub(self, rhs: &BalancedInt) -> BalancedInt {
        self + &(-rhs)
    }
}
impl Mul for &BalancedInt {
    type Output = BalancedInt;
    fn mul(self, rhs: &BalancedInt) -> BalancedInt {
        self.mul_exact(rhs)
    }
}
impl Ord for BalancedInt {
    fn cmp(&self, other: &Self) -> Ordering {
        // Sign first, then length (normalized), then digits top-down.
        match self.sign().cmp(&other.sign()) {
            Ordering::Equal => {}
            o => return o,
        }
        if self.is_zero() {
            return Ordering::Equal;
        }
        let len_ord = self.digits.len().cmp(&other.digits.len());
        let len_ord = if self.sign() == Trit::Neg {
            len_ord.reverse()
        } else {
            len_ord
        };
        if len_ord != Ordering::Equal {
            return len_ord;
        }
        for i in (0..self.digits.len()).rev() {
            match self.digits[i].cmp(&other.digits[i]) {
                Ordering::Equal => {}
                o => return o,
            }
        }
        Ordering::Equal
    }
}
impl PartialOrd for BalancedInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl From<i128> for BalancedInt {
    fn from(v: i128) -> Self {
        Self::from_i128(v)
    }
}
impl From<i64> for BalancedInt {
    fn from(v: i64) -> Self {
        Self::from_i128(v as i128)
    }
}

// ---------------------------------------------------------------- TritVec

/// A vector of trits: the shared type applications should have shared.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TritVec(pub Vec<Trit>);

impl TritVec {
    /// From a slice.
    pub fn new(v: &[Trit]) -> Self {
        TritVec(v.to_vec())
    }
    /// Length.
    pub fn len(&self) -> usize {
        self.0.len()
    }
    /// Is empty?
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Dot product in Z₃. Panics on length mismatch (as in silo-core).
    pub fn dot_z3(&self, other: &TritVec) -> Trit {
        assert_eq!(self.len(), other.len(), "dot_z3 length mismatch");
        let s: i64 = self
            .0
            .iter()
            .zip(&other.0)
            .map(|(a, b)| a.value() as i64 * b.value() as i64)
            .sum();
        Trit::from_mod3(s)
    }

    /// Exact integer dot product.
    pub fn dot_int(&self, other: &TritVec) -> i64 {
        assert_eq!(self.len(), other.len(), "dot_int length mismatch");
        self.0
            .iter()
            .zip(&other.0)
            .map(|(a, b)| a.value() as i64 * b.value() as i64)
            .sum()
    }

    /// Manhattan (L1) distance over {−1,0,+1}.
    pub fn manhattan(&self, other: &TritVec) -> u64 {
        assert_eq!(self.len(), other.len(), "manhattan length mismatch");
        self.0
            .iter()
            .zip(&other.0)
            .map(|(a, b)| (a.value() as i64 - b.value() as i64).unsigned_abs())
            .sum()
    }

    /// Hamming distance (positions that differ).
    pub fn hamming(&self, other: &TritVec) -> usize {
        assert_eq!(self.len(), other.len(), "hamming length mismatch");
        self.0.iter().zip(&other.0).filter(|(a, b)| a != b).count()
    }

    /// Pointwise lattice meet (min).
    pub fn meet(&self, other: &TritVec) -> TritVec {
        assert_eq!(self.len(), other.len());
        TritVec(
            self.0
                .iter()
                .zip(&other.0)
                .map(|(a, b)| (*a).min(*b))
                .collect(),
        )
    }

    /// Pointwise lattice join (max).
    pub fn join(&self, other: &TritVec) -> TritVec {
        assert_eq!(self.len(), other.len());
        TritVec(
            self.0
                .iter()
                .zip(&other.0)
                .map(|(a, b)| (*a).max(*b))
                .collect(),
        )
    }

    /// Pointwise negation.
    pub fn neg(&self) -> TritVec {
        TritVec(self.0.iter().map(|t| -*t).collect())
    }

    /// Pointwise Z₃ addition.
    pub fn add_z3(&self, other: &TritVec) -> TritVec {
        assert_eq!(self.len(), other.len());
        TritVec(
            self.0
                .iter()
                .zip(&other.0)
                .map(|(a, b)| a.add_z3(*b))
                .collect(),
        )
    }

    /// Consensus (per-coordinate median) of three vectors.
    pub fn consensus3(a: &TritVec, b: &TritVec, c: &TritVec) -> TritVec {
        assert_eq!(a.len(), b.len());
        assert_eq!(a.len(), c.len());
        TritVec(
            (0..a.len())
                .map(|i| Trit::consensus3(a.0[i], b.0[i], c.0[i]))
                .collect(),
        )
    }

    /// Shannon entropy of the trit distribution, in bits (max log₂3 ≈ 1.585).
    /// This is the one float in the crate; it is a statistic, not arithmetic.
    pub fn entropy_bits(&self) -> f64 {
        if self.0.is_empty() {
            return 0.0;
        }
        let mut counts = [0usize; 3];
        for t in &self.0 {
            counts[(t.value() + 1) as usize] += 1;
        }
        let n = self.0.len() as f64;
        counts
            .iter()
            .filter(|&&c| c > 0)
            .map(|&c| {
                let p = c as f64 / n;
                -p * p.log2()
            })
            .sum()
    }

    /// Packed form, 5 trits/byte (see [`pack5`]).
    pub fn pack(&self) -> Vec<u8> {
        pack5(&self.0)
    }
}

// ------------------------------------------------------- Z3 polynomials etc

/// Evaluate a polynomial over Z₃ at `x` (coefficients little-endian).
pub fn poly_eval_z3(coeffs: &[Trit], x: Trit) -> Trit {
    let mut acc = Trit::Zero;
    for c in coeffs.iter().rev() {
        acc = acc.mul_z3(x).add_z3(*c);
    }
    acc
}

/// Convolution over Z₃: `out[k] = Σ a[i]·b[k−i] (mod 3)`, reduced once per
/// output (the silo-core 0.1.1 semantics: sum ordinary integers, mod at end).
pub fn convolve_z3(a: &[Trit], b: &[Trit]) -> Vec<Trit> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut cols = vec![0i64; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            cols[i + j] += x.value() as i64 * y.value() as i64;
        }
    }
    cols.iter().map(|&c| Trit::from_mod3(c)).collect()
}

/// Determinant of a 3×3 trit matrix, in Z₃.
pub fn det3_z3(m: &[[Trit; 3]; 3]) -> Trit {
    let v = |i: usize, j: usize| m[i][j].value() as i64;
    let d = v(0, 0) * (v(1, 1) * v(2, 2) - v(1, 2) * v(2, 1))
        - v(0, 1) * (v(1, 0) * v(2, 2) - v(1, 2) * v(2, 0))
        + v(0, 2) * (v(1, 0) * v(2, 1) - v(1, 1) * v(2, 0));
    Trit::from_mod3(d)
}

// ---------------------------------------------------------------- TritTrie

/// A trie keyed by trit sequences — the data-structure parity slice.
/// Each node branches 3 ways (Neg/Zero/Pos); lookup is O(key length),
/// independent of how many keys are stored. This is what `ternary-btree`
/// style applications reduce to once the key type is shared.
#[derive(Debug, Default)]
pub struct TritTrie<V> {
    value: Option<V>,
    children: [Option<Box<TritTrie<V>>>; 3],
    len: usize,
}

impl<V> TritTrie<V> {
    /// Empty trie.
    pub fn new() -> Self {
        TritTrie {
            value: None,
            children: [None, None, None],
            len: 0,
        }
    }

    fn idx(t: Trit) -> usize {
        (t.value() + 1) as usize
    }

    /// Insert; returns the previous value for this key, if any.
    pub fn insert(&mut self, key: &[Trit], value: V) -> Option<V> {
        if !self.contains(key) {
            self.len += 1;
        }
        let mut node = self;
        for &t in key {
            node = node.children[Self::idx(t)].get_or_insert_with(|| {
                Box::new(TritTrie {
                    value: None,
                    children: [None, None, None],
                    len: 0,
                })
            });
        }
        node.value.replace(value)
    }

    /// Look up a key.
    pub fn get(&self, key: &[Trit]) -> Option<&V> {
        let mut node = self;
        for &t in key {
            node = node.children[Self::idx(t)].as_deref()?;
        }
        node.value.as_ref()
    }

    /// Does the key exist?
    pub fn contains(&self, key: &[Trit]) -> bool {
        self.get(key).is_some()
    }

    /// Number of stored keys.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Is empty?
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Longest common prefix length between `key` and any stored key —
    /// the routing/nearest-prefix query ternary tries exist for.
    pub fn longest_prefix_match(&self, key: &[Trit]) -> usize {
        let mut node = self;
        let mut depth = 0;
        for &t in key {
            match &node.children[Self::idx(t)] {
                Some(child) => {
                    node = child;
                    depth += 1;
                }
                None => break,
            }
        }
        depth
    }
}
