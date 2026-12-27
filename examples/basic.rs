//! Smallest working use: Z3 arithmetic, an exact balanced-ternary
//! integer, and dense packing. Run: `cargo run --example basic`.
use trit_algebra::*;

fn main() {
    // Z3 arithmetic: (+1) + (+1) = 2 = -1 (mod 3).
    assert_eq!(Trit::Pos + Trit::Pos, Trit::Neg);
    println!("(+1) + (+1) = {} in Z3", Trit::Pos + Trit::Pos);

    // Exact integers: 5 = 9 - 3 - 1, written +--; negation is digitwise.
    let five = BalancedInt::from_i128(5);
    assert_eq!(five.to_string(), "+--");
    assert_eq!((-five.clone()).to_string(), "-++");
    println!("5 = {five}, -5 = {}", -&five);

    // Dense packing: 1000 trits in 200 bytes (1.6 bits/trit).
    let v = vec![Trit::Pos; 1000];
    assert_eq!(pack5(&v).len(), 200);
    println!("1000 trits pack into {} bytes", pack5(&v).len());
}
