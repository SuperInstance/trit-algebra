//! Deterministic proving ground: same checksum on every architecture.
//! Run: cargo run --example proving_ground --release
use trit_algebra::*;

fn fnv(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn main() {
    let mut h: u64 = 0xcbf29ce484222325;
    // Exact integer arithmetic sweep.
    let mut acc = BalancedInt::zero();
    for i in -1000i128..=1000 {
        let x = BalancedInt::from_i128(i * 37 + 11);
        acc = &acc + &(&x * &BalancedInt::from_i128(i % 13 - 6));
        h = fnv(h, acc.to_string().as_bytes());
    }
    // Packing roundtrip over a deterministic trit stream.
    let stream: Vec<Trit> = (0..100_000i64)
        .map(|i| Trit::from_mod3(i.wrapping_mul(2654435761) >> 16))
        .collect();
    let packed = pack5(&stream);
    assert_eq!(
        unpack5(&packed, stream.len()).expect("valid packing"),
        stream
    );
    h = fnv(h, &packed);
    // Trie slice.
    let mut trie = TritTrie::new();
    for i in 0..5000i128 {
        let key = BalancedInt::from_i128(i).digits_le().to_vec();
        trie.insert(&key, i);
    }
    h = fnv(h, &trie.len().to_le_bytes());
    println!("acc={acc}");
    println!("packed_bytes={} for {} trits", packed.len(), stream.len());
    println!("trie_keys={}", trie.len());
    println!("checksum={h:016x}");
}
