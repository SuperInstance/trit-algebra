//! Parity against the documented numbers of the originals this core
//! reinvents (COMBINATIONS #6): silo-core 0.1.2, ternary-types 0.3.2.
use trit_algebra::*;

#[test]
fn silo_core_documented_example() {
    // silo-core README: a=[+,-,0], b=[+,+,0]; dot = Neutral, manhattan = 2.
    let a = TritVec::new(&[Trit::Pos, Trit::Neg, Trit::Zero]);
    let b = TritVec::new(&[Trit::Pos, Trit::Pos, Trit::Zero]);
    assert_eq!(a.dot_z3(&b), Trit::Zero);
    assert_eq!(a.manhattan(&b), 2);
    // silo-core entropy example input [+, -, 0, +]: p=(1/4,1/4,1/2)
    // H = 0.5+0.5+0.5 = 1.5 bits exactly.
    let h = TritVec::new(&[Trit::Pos, Trit::Neg, Trit::Zero, Trit::Pos]).entropy_bits();
    assert!((h - 1.5).abs() < 1e-12, "h={h}");
}

#[test]
fn ternary_types_documented_arithmetic() {
    // ternary-types README: Positive*Negative=Negative, Positive+Positive=Negative.
    assert_eq!(Trit::Pos * Trit::Neg, Trit::Neg);
    assert_eq!(Trit::Pos + Trit::Pos, Trit::Neg);
    assert_eq!(-Trit::Zero, Trit::Zero);
    // TritVector dot example: v=[P,N,Z], v·v = N (1+1+0=2≡-1).
    let v = TritVec::new(&[Trit::Pos, Trit::Neg, Trit::Zero]);
    assert_eq!(v.dot_z3(&v), Trit::Neg);
    assert_eq!(v.dot_int(&v), 2);
}

#[test]
fn z3_tables_exhaustive_vs_integer_mod3() {
    for a in Trit::ALL {
        for b in Trit::ALL {
            assert_eq!(a + b, Trit::from_mod3(a.value() as i64 + b.value() as i64));
            assert_eq!(a - b, Trit::from_mod3(a.value() as i64 - b.value() as i64));
            assert_eq!(a * b, Trit::from_mod3(a.value() as i64 * b.value() as i64));
        }
        // Full adder exactness for all carry-ins.
        for c in Trit::ALL {
            let (s, carry) = Trit::full_adder(a, Trit::Pos, c);
            assert_eq!(
                a.value() as i64 + 1 + c.value() as i64,
                s.value() as i64 + 3 * carry.value() as i64
            );
        }
    }
}

#[test]
fn balanced_int_exact_vs_i128() {
    // Deterministic sweep incl. negatives, powers of 3 boundaries.
    let mut vals: Vec<i128> = (-500..=500).collect();
    for k in 0..30 {
        let p = 3i128.pow(k);
        vals.extend([p - 1, p, p + 1, -p + 1, -p, -p - 1]);
    }
    for &x in &vals {
        let bx = BalancedInt::from_i128(x);
        assert_eq!(bx.to_i128(), Some(x), "roundtrip {x}");
        assert_eq!((-bx.clone()).to_i128(), Some(-x));
        assert_eq!(BalancedInt::parse(&bx.to_string()).unwrap(), bx);
    }
    for &x in &vals[..200] {
        for &y in &[0i128, 1, -1, 7, -13, 121, -364] {
            let (bx, by) = (BalancedInt::from_i128(x), BalancedInt::from_i128(y));
            assert_eq!((&bx + &by).to_i128(), Some(x + y));
            assert_eq!((&bx - &by).to_i128(), Some(x - y));
            assert_eq!((&bx * &by).to_i128(), Some(x * y));
            assert_eq!(bx.cmp(&by), x.cmp(&y));
        }
    }
    // Beyond i128: (3^90) exact via shifts, negation symmetry, no float.
    let big = BalancedInt::one().shift_trits(90);
    assert_eq!(big.len_trits(), 91);
    assert_eq!(&big + &(-big.clone()), BalancedInt::zero());
    assert_eq!(big.to_i128(), None); // checked overflow, never wraps
                                     // Known balanced-ternary spelling: 5 = +-- (9-3-1), -5 = -++.
    assert_eq!(BalancedInt::from_i128(5).to_string(), "+--");
    assert_eq!(BalancedInt::from_i128(-5).to_string(), "-++");
    assert_eq!(BalancedInt::parse("10T").unwrap().to_i128(), Some(8));
}

#[test]
fn div_rem_small_exact() {
    for x in -200i128..=200 {
        for d in [-7i64, -3, -2, -1, 1, 2, 3, 5, 9] {
            let (q, r) = BalancedInt::from_i128(x).div_rem_small(d).unwrap();
            assert_eq!(q.to_i128().unwrap() * d as i128 + r as i128, x, "{x}/{d}");
            assert!(r.abs() < d.abs());
        }
    }
    assert!(BalancedInt::one().div_rem_small(0).is_none());
}

#[test]
fn pack5_density_and_rejection() {
    // All 243 five-trit patterns roundtrip through one byte.
    for code in 0u16..243 {
        let mut v = code;
        let trits: Vec<Trit> = (0..5)
            .map(|_| {
                let t = match v % 3 {
                    0 => Trit::Neg,
                    1 => Trit::Zero,
                    _ => Trit::Pos,
                };
                v /= 3;
                t
            })
            .collect();
        let packed = pack5(&trits);
        assert_eq!(packed.len(), 1);
        assert_eq!(unpack5(&packed, 5).unwrap(), trits);
    }
    // 1000 trits -> 200 bytes (1.6 bits/trit, vs 250 bytes at 2 bits/trit).
    let v: Vec<Trit> = (0..1000).map(Trit::from_mod3).collect();
    assert_eq!(pack5(&v).len(), 200);
    assert_eq!(unpack5(&pack5(&v), 1000).unwrap(), v);
    // Bytes >= 243 are not encodings and must not alias.
    assert_eq!(unpack5(&[243], 5), Err(TritError::InvalidPackedByte(243)));
    assert_eq!(unpack5(&[255], 5), Err(TritError::InvalidPackedByte(255)));
}

#[test]
fn lattice_and_logic_laws() {
    for a in Trit::ALL {
        for b in Trit::ALL {
            assert_eq!(a.and(b), b.and(a));
            assert_eq!(a.or(b), b.or(a));
            // De Morgan under Kleene NOT = negation.
            assert_eq!(a.and(b).kleene_not(), a.kleene_not().or(b.kleene_not()));
            // Absorption.
            assert_eq!(a.and(a.or(b)), a);
        }
    }
    // Łukasiewicz: 0 -> 0 is true; Kleene implication would give 0.
    assert_eq!(Trit::Zero.implies_lukasiewicz(Trit::Zero), Trit::Pos);
    assert_eq!(Trit::consensus3(Trit::Pos, Trit::Neg, Trit::Pos), Trit::Pos);
}

#[test]
fn poly_convolve_det_z3() {
    // (1 + x) at x=+1 -> 2 ≡ -1; at x=-1 -> 0.
    assert_eq!(poly_eval_z3(&[Trit::Pos, Trit::Pos], Trit::Pos), Trit::Neg);
    assert_eq!(poly_eval_z3(&[Trit::Pos, Trit::Pos], Trit::Neg), Trit::Zero);
    // [+,+] * [+,+] = [+, - (2 mod3), +]
    assert_eq!(
        convolve_z3(&[Trit::Pos, Trit::Pos], &[Trit::Pos, Trit::Pos]),
        vec![Trit::Pos, Trit::Neg, Trit::Pos]
    );
    let identity = [
        [Trit::Pos, Trit::Zero, Trit::Zero],
        [Trit::Zero, Trit::Pos, Trit::Zero],
        [Trit::Zero, Trit::Zero, Trit::Pos],
    ];
    assert_eq!(det3_z3(&identity), Trit::Pos);
}

#[test]
fn trie_data_structure_slice() {
    let mut trie = TritTrie::new();
    trie.insert(&[Trit::Pos, Trit::Neg], "a");
    trie.insert(&[Trit::Pos, Trit::Pos], "b");
    trie.insert(&[Trit::Neg], "c");
    assert_eq!(trie.len(), 3);
    assert_eq!(trie.get(&[Trit::Pos, Trit::Neg]), Some(&"a"));
    assert_eq!(trie.get(&[Trit::Pos]), None);
    assert_eq!(
        trie.longest_prefix_match(&[Trit::Pos, Trit::Neg, Trit::Pos]),
        2
    );
    assert_eq!(trie.insert(&[Trit::Neg], "c2"), Some("c"));
    assert_eq!(trie.len(), 3);
}
