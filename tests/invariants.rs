//! Invariant tests: every theorem stated in the README, pinned by a test
//! that would fail if the statement were false. Finite domains are checked
//! exhaustively; the case counts are named in each test.
use trit_algebra::*;

/// Z3 is a field: all 27 triples, all 9 pairs.
#[test]
fn z3_is_a_field_exhaustive() {
    for a in Trit::ALL {
        assert_eq!(a + Trit::Zero, a, "additive identity");
        assert_eq!(a * Trit::Pos, a, "multiplicative identity");
        assert_eq!(a + (-a), Trit::Zero, "additive inverse");
        assert_eq!(a - a, Trit::Zero);
        match a.inv_z3() {
            Some(inv) => assert_eq!(a * inv, Trit::Pos, "multiplicative inverse"),
            None => assert_eq!(a, Trit::Zero, "only zero lacks an inverse"),
        }
        for b in Trit::ALL {
            assert_eq!(a + b, b + a, "add commutative");
            assert_eq!(a * b, b * a, "mul commutative");
            for c in Trit::ALL {
                assert_eq!((a + b) + c, a + (b + c), "add associative");
                assert_eq!((a * b) * c, a * (b * c), "mul associative");
                assert_eq!(a * (b + c), a * b + a * c, "distributive");
            }
        }
    }
    // The balanced-residue convention: 2 = -1 (mod 3), -2 = +1 (mod 3).
    assert_eq!(Trit::Pos + Trit::Pos, Trit::Neg);
    assert_eq!(Trit::Neg + Trit::Neg, Trit::Pos);
    assert_eq!(Trit::from_mod3(-4), Trit::Neg); // -4 = 2 (mod 3)
    assert_eq!(Trit::from_mod3(-5), Trit::Pos); // -5 = 1 (mod 3)
}

/// {Neg < Zero < Pos} with meet = min, join = max is a distributive
/// lattice, and Kleene NOT is its order-reversing involution: 9 pairs.
#[test]
fn lattice_laws_exhaustive() {
    for a in Trit::ALL {
        assert_eq!(a.and(a), a, "meet idempotent");
        assert_eq!(a.or(a), a, "join idempotent");
        assert_eq!(a.kleene_not().kleene_not(), a, "NOT involution");
        for b in Trit::ALL {
            assert_eq!(a.and(b), b.and(a));
            assert_eq!(a.or(b), b.or(a));
            assert_eq!(a.and(a.or(b)), a, "absorption");
            assert_eq!(a.or(a.and(b)), a, "absorption");
            // De Morgan.
            assert_eq!(a.and(b).kleene_not(), a.kleene_not().or(b.kleene_not()));
            assert_eq!(a.or(b).kleene_not(), a.kleene_not().and(b.kleene_not()));
            for c in Trit::ALL {
                assert_eq!(a.and(b.or(c)), a.and(b).or(a.and(c)), "meet distributes");
                assert_eq!(a.or(b.and(c)), a.or(b).and(a.or(c)), "join distributes");
            }
        }
    }
}

/// Lukasiewicz implication table, all 9 pairs, against the scaled
/// definition min(1, 1 - a + b) on {-1, 0, +1}.
#[test]
fn lukasiewicz_table_exhaustive() {
    let table = [
        // b:      Neg         Zero        Pos
        [Trit::Pos, Trit::Pos, Trit::Pos],  // a = Neg
        [Trit::Zero, Trit::Pos, Trit::Pos], // a = Zero
        [Trit::Neg, Trit::Zero, Trit::Pos], // a = Pos
    ];
    for (i, a) in Trit::ALL.iter().enumerate() {
        for (j, b) in Trit::ALL.iter().enumerate() {
            assert_eq!(a.implies_lukasiewicz(*b), table[i][j], "{a} -> {b}");
        }
    }
    // The distinguishing case: 0 -> 0 is true here; Kleene implication
    // max(-a, b) would give Zero.
    assert_eq!(Trit::Zero.implies_lukasiewicz(Trit::Zero), Trit::Pos);
}

/// Full adder is exact: a + b + carry_in = sum + 3*carry, all 27 triples.
#[test]
fn full_adder_exact_exhaustive() {
    for a in Trit::ALL {
        for b in Trit::ALL {
            for cin in Trit::ALL {
                let (sum, carry) = Trit::full_adder(a, b, cin);
                assert_eq!(
                    a.value() as i64 + b.value() as i64 + cin.value() as i64,
                    sum.value() as i64 + 3 * carry.value() as i64,
                    "{a} + {b} + {cin}"
                );
            }
        }
    }
}

/// consensus3 is the median: majority when a value repeats, Zero when
/// all three differ. All 27 triples.
#[test]
fn consensus3_is_median_exhaustive() {
    for a in Trit::ALL {
        for b in Trit::ALL {
            for c in Trit::ALL {
                let mut v = [a, b, c];
                v.sort();
                assert_eq!(Trit::consensus3(a, b, c), v[1]);
            }
        }
    }
    assert_eq!(
        Trit::consensus3(Trit::Neg, Trit::Zero, Trit::Pos),
        Trit::Zero
    );
}

/// Balanced-ternary representation: all 81 four-trit patterns give the
/// 81 distinct integers in [-(3^4-1)/2, (3^4-1)/2] = [-40, 40], each
/// exactly once after normalisation.
#[test]
fn balanced_representation_unique_and_complete() {
    let mut seen = std::collections::HashSet::new();
    for code in 0..81u32 {
        let mut v = code;
        let digits: Vec<Trit> = (0..4)
            .map(|_| {
                let t = Trit::ALL[(v % 3) as usize];
                v /= 3;
                t
            })
            .collect();
        let x = BalancedInt::from_digits_le(&digits);
        let value = x.to_i128().expect("4 trits fit i128");
        assert!((-40..=40).contains(&value), "range bound: {value}");
        assert!(seen.insert(value), "duplicate value {value}");
        // Normalised: most significant digit non-zero unless zero itself.
        if x.is_zero() {
            assert_eq!(x.len_trits(), 1);
        } else {
            assert_ne!(x.sign(), Trit::Zero);
            assert_eq!(x.sign(), Trit::sign(value as i64));
        }
        // Negation is digitwise, same length, and an involution.
        let neg = -x.clone();
        assert_eq!(neg.len_trits(), x.len_trits());
        assert_eq!(-neg, x);
        assert_eq!(x.abs().to_i128(), Some(value.abs()));
        // Print/parse roundtrip.
        assert_eq!(BalancedInt::parse(&x.to_string()).expect("parse"), x);
    }
    assert_eq!(seen.len(), 81);
}

/// shift_trits multiplies by 3^k exactly, including past i128.
#[test]
fn shift_trits_is_multiply_by_power_of_three() {
    for x in [-100i128, -5, -1, 0, 1, 5, 100] {
        for k in 0..10usize {
            let shifted = BalancedInt::from_i128(x).shift_trits(k);
            assert_eq!(shifted.to_i128(), Some(x * 3i128.pow(k as u32)));
        }
    }
    let big = BalancedInt::one().shift_trits(90); // 3^90 > i128::MAX
    assert_eq!(big.len_trits(), 91);
    assert_eq!(big.to_i128(), None, "checked overflow, never wraps");
    assert_eq!(BalancedInt::zero().shift_trits(90), BalancedInt::zero());
}

/// div_rem_small: x = q*d + r, |r| < |d|, r has the dividend's sign
/// or is zero (truncating division).
#[test]
fn div_rem_small_sign_convention() {
    for x in -200i128..=200 {
        for d in [-9i64, -7, -3, -2, -1, 1, 2, 3, 5, 9] {
            let (q, r) = BalancedInt::from_i128(x)
                .div_rem_small(d)
                .expect("non-zero divisor");
            assert_eq!(q.to_i128().expect("fits") * d as i128 + r as i128, x);
            assert!(r.abs() < d.abs());
            assert!(r == 0 || (r < 0) == (x < 0), "sign of {x} mod {d}");
        }
    }
    assert!(BalancedInt::one().div_rem_small(0).is_none());
}

/// pack5/unpack5: bijection on all 243 five-trit patterns; byte count
/// is ceil(n/5); invalid and insufficient inputs are named errors.
#[test]
fn pack5_bijection_and_errors() {
    let mut bytes = std::collections::HashSet::new();
    for code in 0u16..243 {
        let mut v = code;
        let trits: Vec<Trit> = (0..5)
            .map(|_| {
                let t = Trit::ALL[(v % 3) as usize];
                v /= 3;
                t
            })
            .collect();
        let packed = pack5(&trits);
        assert_eq!(packed.len(), 1);
        assert!(bytes.insert(packed[0]), "packing is injective");
        assert_eq!(unpack5(&packed, 5).expect("valid"), trits);
    }
    assert_eq!(bytes.len(), 243);
    assert_eq!(pack5(&[]).len(), 0);
    assert_eq!(unpack5(&[], 0).expect("empty"), Vec::<Trit>::new());
    for n in [1usize, 4, 5, 6, 999, 1000] {
        let v: Vec<Trit> = (0..n as i64).map(Trit::from_mod3).collect();
        assert_eq!(pack5(&v).len(), (n + 4) / 5);
        assert_eq!(unpack5(&pack5(&v), n).expect("roundtrip"), v);
    }
    // 1000 trits -> 200 bytes = 1.6 bits/trit (2-bit packing: 250 bytes).
    // Bytes >= 243 are not encodings and must not alias.
    for b in [243u8, 244, 255] {
        assert_eq!(unpack5(&[b], 5), Err(TritError::InvalidPackedByte(b)));
    }
    // Insufficient bytes is its own error, not "empty".
    assert_eq!(
        unpack5(&[0], 6),
        Err(TritError::InsufficientPackedBytes { needed: 2, got: 1 })
    );
    assert_eq!(
        unpack5(&[], 1),
        Err(TritError::InsufficientPackedBytes { needed: 1, got: 0 })
    );
    // Trailing bytes beyond ceil(len/5) are ignored, even invalid ones.
    assert_eq!(unpack5(&[0, 255], 5).expect("trailing ignored").len(), 5);
}

/// Checked vector operations return None on length mismatch; the
/// panicking forms agree with them when lengths match.
#[test]
fn checked_vec_ops() {
    let a = TritVec::new(&[Trit::Pos, Trit::Neg, Trit::Zero]);
    let b = TritVec::new(&[Trit::Pos, Trit::Pos]);
    assert_eq!(a.checked_dot_z3(&b), None);
    assert_eq!(a.checked_dot_int(&b), None);
    assert_eq!(a.checked_manhattan(&b), None);
    assert_eq!(a.checked_hamming(&b), None);
    assert_eq!(a.checked_meet(&b), None);
    assert_eq!(a.checked_join(&b), None);
    assert_eq!(a.checked_add_z3(&b), None);
    assert_eq!(TritVec::checked_consensus3(&a, &a, &b), None);

    let c = TritVec::new(&[Trit::Pos, Trit::Pos, Trit::Zero]);
    assert_eq!(a.checked_dot_z3(&c), Some(a.dot_z3(&c)));
    assert_eq!(a.checked_dot_int(&c), Some(0)); // 1 - 1 + 0
    assert_eq!(a.checked_manhattan(&c), Some(2));
    assert_eq!(a.checked_hamming(&c), Some(1));
    assert_eq!(
        a.meet(&c),
        TritVec::new(&[Trit::Pos, Trit::Neg, Trit::Zero])
    );
    assert_eq!(
        a.join(&c),
        TritVec::new(&[Trit::Pos, Trit::Pos, Trit::Zero])
    );
    // dot_int bound: |dot| <= len, equality iff a == b or a == -b
    // coordinatewise on non-zero entries.
    assert_eq!(a.dot_int(&a), 2);
    assert_eq!(a.dot_int(&a.neg()), -2);
}

#[test]
#[should_panic(expected = "length mismatch")]
fn panicking_vec_op_panics_on_mismatch() {
    let a = TritVec::new(&[Trit::Pos]);
    let b = TritVec::new(&[Trit::Pos, Trit::Pos]);
    let _ = a.dot_z3(&b);
}

/// Entropy: 0 for empty and for a constant vector, log2(3) at uniform,
/// 1.5 bits for the distribution (1/4, 1/4, 1/2).
#[test]
fn entropy_bounds() {
    assert_eq!(TritVec::new(&[]).entropy_bits(), 0.0);
    assert_eq!(TritVec::new(&[Trit::Pos; 10]).entropy_bits(), 0.0);
    let uniform = TritVec::new(&[Trit::Neg, Trit::Zero, Trit::Pos]);
    assert!((uniform.entropy_bits() - 3f64.log2()).abs() < 1e-12);
    let h = TritVec::new(&[Trit::Pos, Trit::Neg, Trit::Zero, Trit::Pos]).entropy_bits();
    assert!((h - 1.5).abs() < 1e-12);
}

/// Convolution is polynomial multiplication in Z3[x]:
/// eval(convolve(a, b), x) = eval(a, x) * eval(b, x) in Z3.
/// All coefficient triples (27 x 27) at all three points.
#[test]
fn convolve_is_polynomial_multiplication() {
    let polys: Vec<Vec<Trit>> = (0..27u32)
        .map(|code| {
            let mut v = code;
            (0..3)
                .map(|_| {
                    let t = Trit::ALL[(v % 3) as usize];
                    v /= 3;
                    t
                })
                .collect()
        })
        .collect();
    for a in &polys {
        for b in &polys {
            let product = convolve_z3(a, b);
            assert_eq!(product.len(), a.len() + b.len() - 1);
            for x in Trit::ALL {
                assert_eq!(
                    poly_eval_z3(&product, x),
                    poly_eval_z3(a, x) * poly_eval_z3(b, x)
                );
            }
        }
    }
    assert_eq!(convolve_z3(&[], &[Trit::Pos]), Vec::<Trit>::new());
    assert_eq!(poly_eval_z3(&[], Trit::Pos), Trit::Zero);
    // A polynomial over Z3 is not determined by its values: x^3 - x
    // vanishes at every point of Z3 (Fermat's little theorem).
    let f = [Trit::Zero, Trit::Neg, Trit::Zero, Trit::Pos];
    for x in Trit::ALL {
        assert_eq!(poly_eval_z3(&f, x), Trit::Zero);
    }
}

/// det3_z3 against the permutation definition, on a deterministic
/// sweep of matrices; row swap negates, duplicate rows vanish.
#[test]
fn det3_matches_permutation_definition() {
    let perms: [([usize; 3], i64); 6] = [
        ([0, 1, 2], 1),
        ([0, 2, 1], -1),
        ([1, 0, 2], -1),
        ([1, 2, 0], 1),
        ([2, 0, 1], 1),
        ([2, 1, 0], -1),
    ];
    for seed in 0..500i64 {
        let m: [[Trit; 3]; 3] = std::array::from_fn(|i| {
            std::array::from_fn(|j| Trit::from_mod3(seed * 31 + (i * 3 + j) as i64 * 17 + 5))
        });
        let det: i64 = perms
            .iter()
            .map(|(p, sign)| sign * (0..3).map(|i| m[i][p[i]].value() as i64).product::<i64>())
            .sum();
        assert_eq!(det3_z3(&m), Trit::from_mod3(det), "seed {seed}");
        let swapped = [m[1], m[0], m[2]];
        assert_eq!(det3_z3(&swapped), -det3_z3(&m), "row swap negates");
        let dup = [m[0], m[0], m[2]];
        assert_eq!(det3_z3(&dup), Trit::Zero, "duplicate rows vanish");
    }
}

/// Trie semantics, including the exact meaning of longest_prefix_match
/// and the empty key.
#[test]
fn trie_semantics() {
    let mut trie = TritTrie::new();
    assert!(trie.is_empty());
    assert_eq!(trie.longest_prefix_match(&[Trit::Pos]), 0);
    trie.insert(&[Trit::Pos, Trit::Neg, Trit::Pos], "a");
    // The shared prefix need not itself be a stored key.
    assert_eq!(trie.longest_prefix_match(&[Trit::Pos, Trit::Neg]), 2);
    assert_eq!(trie.get(&[Trit::Pos, Trit::Neg]), None);
    assert_eq!(trie.get(&[Trit::Pos, Trit::Neg, Trit::Pos]), Some(&"a"));
    assert_eq!(
        trie.longest_prefix_match(&[Trit::Pos, Trit::Neg, Trit::Pos, Trit::Pos]),
        3
    );
    assert_eq!(trie.longest_prefix_match(&[Trit::Neg]), 0);
    // Empty key is a valid key, stored at the root.
    assert_eq!(trie.insert(&[], "root"), None);
    assert_eq!(trie.get(&[]), Some(&"root"));
    assert_eq!(trie.len(), 2);
    // Overwrite returns the old value and does not grow the trie.
    assert_eq!(trie.insert(&[], "root2"), Some("root"));
    assert_eq!(trie.len(), 2);
    assert!(trie.contains(&[Trit::Pos, Trit::Neg, Trit::Pos]));
    assert!(!trie.contains(&[Trit::Pos]));
}

/// Parse errors are named; digit aliases parse as documented.
#[test]
fn parse_errors_and_aliases() {
    assert_eq!(BalancedInt::parse(""), Err(TritError::Empty));
    assert_eq!(BalancedInt::parse("+x-"), Err(TritError::InvalidDigit('x')));
    // 10T = 9 + 0 - 1 = 8; +-- = 9 - 3 - 1 = 5.
    assert_eq!(BalancedInt::parse("10T").expect("parse").to_i128(), Some(8));
    assert_eq!(BalancedInt::parse("+--").expect("parse").to_i128(), Some(5));
    assert_eq!(
        BalancedInt::parse("000").expect("parse"),
        BalancedInt::zero()
    );
    assert_eq!(Trit::from_char('T'), Some(Trit::Neg));
    assert_eq!(Trit::from_char('2'), None);
}
