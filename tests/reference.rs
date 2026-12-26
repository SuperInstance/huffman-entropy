//! Coders against brute force on small random inputs, and bad input.
use huffman_entropy::*;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

/// Smallest total weight * length over every length assignment that fits Kraft.
fn best_cost(weights: &[u64], lengths: &mut Vec<usize>) -> u64 {
    if lengths.len() == weights.len() {
        let fits = lengths.iter().map(|&l| 1u64 << (8 - l)).sum::<u64>() <= 256;
        let cost = weights
            .iter()
            .zip(lengths.iter())
            .map(|(w, &l)| w * l as u64)
            .sum();
        return if fits { cost } else { u64::MAX };
    }
    (1..=5)
        .map(|l| {
            lengths.push(l);
            let c = best_cost(weights, lengths);
            lengths.pop();
            c
        })
        .min()
        .unwrap()
}

#[test]
fn trees_and_lengths_are_optimal() {
    let mut r = Rng(1);
    for _ in 0..300 {
        let n = 1 + r.below(6) as usize;
        let weights: Vec<u64> = (0..n).map(|_| 1 + r.below(30)).collect();
        let want = best_cost(&weights, &mut Vec::new());
        let symbols: Vec<(u8, u64)> = weights
            .iter()
            .enumerate()
            .map(|(i, &w)| (i as u8, w))
            .collect();
        let codes = build_huffman_tree(&symbols).unwrap().codes();
        let got: u64 = symbols
            .iter()
            .map(|&(s, w)| w * codes[&s].len() as u64)
            .sum();
        assert_eq!(got, want, "{weights:?}");

        let total: u64 = weights.iter().sum();
        let probs: Vec<f64> = weights.iter().map(|&w| w as f64 / total as f64).collect();
        let lengths = optimal_lengths(&probs).unwrap();
        let got: u64 = weights
            .iter()
            .zip(&lengths)
            .map(|(w, &l)| w * l as u64)
            .sum();
        assert_eq!(got, want, "{probs:?}");

        let pairs: Vec<(u8, usize)> = lengths
            .iter()
            .enumerate()
            .map(|(i, &l)| (i as u8, l))
            .collect();
        let canon = CanonicalHuffman::from_lengths(&pairs).unwrap();
        let message: Vec<u8> = (0..20).map(|_| r.below(n as u64) as u8).collect();
        let bits: Vec<u8> = message
            .iter()
            .flat_map(|s| canon.codes()[s].clone())
            .collect();
        assert_eq!(canon.decode(&bits), Some(message));
    }
}

#[test]
fn kraft_is_exact_and_decides_canonical_codes() {
    let mut r = Rng(2);
    for _ in 0..3000 {
        let n = 1 + r.below(8) as usize;
        let lengths: Vec<usize> = (0..n).map(|_| 1 + r.below(5) as usize).collect();
        let fits = lengths.iter().map(|&l| 1u64 << (8 - l)).sum::<u64>() <= 256;
        assert_eq!(verify_kraft_inequality(&lengths), fits, "{lengths:?}");
        let pairs: Vec<(u8, usize)> = lengths
            .iter()
            .enumerate()
            .map(|(i, &l)| (i as u8, l))
            .collect();
        match CanonicalHuffman::from_lengths(&pairs) {
            Ok(code) => {
                assert!(fits);
                let all: Vec<&Vec<u8>> = code.codes().values().collect();
                for (i, a) in all.iter().enumerate() {
                    assert!(all
                        .iter()
                        .enumerate()
                        .all(|(j, b)| i == j || !b.starts_with(a)));
                }
            }
            Err(_) => assert!(!fits, "{lengths:?}"),
        }
    }
    assert!(!verify_kraft_inequality(&[1, 1, 200]));
    assert!(verify_kraft_inequality(&[usize::MAX]));
}

#[test]
fn adaptive_coder_round_trips_and_compresses() {
    let mut r = Rng(3);
    for _ in 0..300 {
        let alphabet = 1 + r.below(9) as usize;
        let message: Vec<usize> = (0..r.below(60))
            .map(|_| r.below(alphabet as u64) as usize)
            .collect();
        let bits = AdaptiveHuffman::new(alphabet).encode(&message).unwrap();
        let mut decoder = AdaptiveHuffman::new(alphabet);
        assert_eq!(decoder.decode(&bits, message.len()).unwrap(), message);
        if !message.is_empty() {
            let mut decoder = AdaptiveHuffman::new(alphabet);
            assert!(decoder
                .decode(&bits[..bits.len() - 1], message.len())
                .is_err());
        }
    }
    let bits = AdaptiveHuffman::new(4).encode(&[2; 100]).unwrap();
    assert!(bits.len() <= 103, "{}", bits.len());
}

#[test]
fn bad_input_is_refused() {
    assert!(build_huffman_tree(&[]).is_err());
    assert!(build_huffman_tree(&[(1, 2), (1, 3)]).is_err());
    assert!(build_huffman_tree(&[(1, u64::MAX), (2, 1)]).is_err());
    let one = build_huffman_tree(&[(255, 7)]).unwrap();
    assert_eq!(one.codes()[&255], vec![0]);
    assert_eq!(one.decode(&[0, 0]), Some(vec![255, 255]));
    assert_eq!(one.decode(&[1]), None);
    let tree = build_huffman_tree(&[(0, 1), (1, 1), (2, 5)]).unwrap();
    let code = tree.codes()[&0].clone();
    assert_eq!(tree.decode(&code[..1]), None, "stops inside a code");
    assert_eq!(tree.decode(&[2]), None);
    assert!(CanonicalHuffman::from_lengths(&[(1, 1), (2, 1), (3, 1)]).is_err());
    assert!(CanonicalHuffman::from_lengths(&[(1, 0)]).is_err());
    assert!(AdaptiveHuffman::new(0).encode(&[0]).is_err());
    assert!(AdaptiveHuffman::new(usize::MAX).encode(&[0]).is_err());
    assert!(AdaptiveHuffman::new(2).encode(&[2]).is_err());
    assert!(AdaptiveHuffman::new(2).decode(&[0], usize::MAX).is_err());
    assert!(shannon_entropy(&[0.5, f64::NAN]).is_nan());
    assert!(shannon_entropy(&[-0.5, 1.5]).is_nan());
    assert!((renyi_entropy(&[0.5, 0.5], 5000.0) - 1.0).abs() < 1e-9);
    assert!((renyi_entropy(&[0.75, 0.25], f64::INFINITY) - (4.0f64 / 3.0).log2()).abs() < 1e-12);
    assert!(
        (tsallis_entropy(&[0.5, 0.5], 1.0) - tsallis_entropy(&[0.5, 0.5], 1.000001)).abs() < 1e-5
    );
}

#[test]
fn empty_is_not_a_distribution_and_one_symbol_has_one_code() {
    assert!(shannon_entropy(&[]).is_nan());
    assert!(renyi_entropy(&[], 2.0).is_nan());
    assert!(tsallis_entropy(&[], 2.0).is_nan());
    assert!(AdaptiveHuffman::new(1).decode(&[1], 1).is_err());
}
