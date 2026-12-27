//! Application-as-example: ternary voting is consensus3 + pack5 storage,
//! not a new crate. 15 voters (8 for, 4 against, 3 abstaining) pack into
//! 3 bytes; the exact tally is +4, written `++` in balanced ternary.
use trit_algebra::*;

fn main() {
    let mut votes = vec![Trit::Pos; 8];
    votes.extend([Trit::Neg; 4]);
    votes.extend([Trit::Zero; 3]);
    let votes = TritVec(votes);
    assert_eq!(votes.len(), 15);
    assert_eq!(votes.pack().len(), 3);
    println!(
        "votes packed: {:?} ({} trits -> {} bytes)",
        votes.pack(),
        votes.len(),
        votes.pack().len()
    );
    // Roundtrip: the packed bytes are the ballot box.
    assert_eq!(
        unpack5(&votes.pack(), votes.len()).expect("valid packing"),
        votes.0
    );

    // Per-coordinate median of three panels that agree on the outcome.
    let panel = TritVec::consensus3(&votes, &votes, &votes.neg());
    assert_eq!(panel, votes);
    println!("consensus of three panels, first vote: {}", panel.0[0]);

    // Exact tally: dot with the all-ones vector counts for minus against.
    let tally = votes.dot_int(&TritVec::new(&[Trit::Pos; 15]));
    assert_eq!(tally, 4);
    println!(
        "exact tally as BalancedInt: {} (= {tally})",
        BalancedInt::from_i128(tally as i128)
    );
}
