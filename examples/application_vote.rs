//! Application-as-example: ternary voting is consensus3 + pack5 storage,
//! not a new crate. 15 voters pack into 3 bytes.
use trit_algebra::*;
fn main() {
    let votes = TritVec::new(&[Trit::Pos, Trit::Pos, Trit::Neg, Trit::Zero, Trit::Pos]);
    println!(
        "votes packed: {:?} ({} trits -> {} byte)",
        votes.pack(),
        votes.len(),
        votes.pack().len()
    );
    println!(
        "consensus of three panels: {}",
        TritVec::consensus3(&votes, &votes.neg(), &votes).0[0]
    );
    println!(
        "exact tally as BalancedInt: {}",
        BalancedInt::from_i128(votes.dot_int(&TritVec::new(&[Trit::Pos; 5])) as i128)
    );
}
