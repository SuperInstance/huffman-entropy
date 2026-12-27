//! # huffman-entropy
//!
//! A comprehensive library for Huffman coding and entropy calculation in pure Rust.
//!
//! Input that cannot be coded is a [`HuffmanError`]; entropies of something that is
//! not a distribution are NaN.
//!
//! Provides optimal and adaptive Huffman coding, multiple entropy measures
//! (Shannon, Rényi, Tsallis), Kraft inequality verification, and canonical
//! Huffman code construction.

#![forbid(unsafe_code)]
pub mod adaptive;
pub mod canonical;
pub mod entropy;
mod error;
pub mod huffman;
pub mod kraft;

pub use adaptive::AdaptiveHuffman;
pub use canonical::CanonicalHuffman;
pub use entropy::{renyi_entropy, shannon_entropy, tsallis_entropy, EntropyResult};
pub use error::HuffmanError;
pub use huffman::{build_huffman_tree, HuffmanCode, HuffmanTree};
pub use kraft::{optimal_lengths, verify_kraft_inequality};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shannon_entropy_uniform() {
        let probs = vec![0.25, 0.25, 0.25, 0.25];
        let h = shannon_entropy(&probs);
        assert!((h - 2.0).abs() < 1e-9);
    }

    #[test]
    fn test_shannon_entropy_single() {
        let probs = vec![1.0];
        let h = shannon_entropy(&probs);
        assert!(h.abs() < 1e-9);
    }

    #[test]
    fn test_shannon_entropy_biased() {
        let probs = vec![0.5, 0.5];
        let h = shannon_entropy(&probs);
        assert!((h - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_renyi_entropy_order_1() {
        let probs = vec![0.25, 0.25, 0.25, 0.25];
        let h = renyi_entropy(&probs, 1.0);
        // Rényi at α=1 should approach Shannon
        assert!((h - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_renyi_entropy_order_2() {
        let probs = vec![0.5, 0.5];
        let h = renyi_entropy(&probs, 2.0);
        assert!((h - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_tsallis_entropy() {
        let probs = vec![0.5, 0.5];
        let h = tsallis_entropy(&probs, 2.0);
        // Tsallis at q=2: (1 - sum(p^2)) / (q-1) = (1 - 0.5) / 1 = 0.5
        assert!((h - 0.5).abs() < 1e-9);
    }

    #[test]
    fn test_huffman_tree_basic() {
        let symbols = vec![
            (b'a', 5),
            (b'b', 9),
            (b'c', 12),
            (b'd', 13),
            (b'e', 16),
            (b'f', 45),
        ];
        let tree = build_huffman_tree(&symbols).unwrap();
        let codes = tree.codes();
        assert_eq!(codes.len(), 6);
        // Most frequent symbol should have shortest code
        let f_len = codes.get(&b'f').unwrap().len();
        for code in codes.values() {
            assert!(code.len() >= f_len);
        }
    }

    #[test]
    fn test_huffman_roundtrip() {
        let symbols = vec![
            (b'a', 5),
            (b'b', 9),
            (b'c', 12),
            (b'd', 13),
            (b'e', 16),
            (b'f', 45),
        ];
        let tree = build_huffman_tree(&symbols).unwrap();
        let codes = tree.codes();
        let msg = vec![b'f', b'f', b'e', b'd', b'c', b'b', b'a'];
        let encoded: Vec<u8> = msg
            .iter()
            .flat_map(|&s| codes.get(&s).unwrap().clone())
            .collect();
        let decoded = tree.decode(&encoded).unwrap();
        assert_eq!(decoded, msg);
    }

    #[test]
    fn test_huffman_two_symbols() {
        let symbols = vec![(0u8, 1), (1u8, 1)];
        let tree = build_huffman_tree(&symbols).unwrap();
        let codes = tree.codes();
        assert_eq!(codes.len(), 2);
        // Each should be 1 bit
        for code in codes.values() {
            assert_eq!(code.len(), 1);
        }
    }

    #[test]
    fn test_adaptive_huffman_encode_decode() {
        let mut ah = AdaptiveHuffman::new(4);
        let msg = vec![0, 1, 2, 3, 0, 1, 2, 0, 1, 0];
        let encoded = ah.encode(&msg).unwrap();
        let mut ah2 = AdaptiveHuffman::new(4);
        let decoded = ah2.decode(&encoded, msg.len());
        assert_eq!(decoded, Ok(msg));
    }

    #[test]
    fn test_adaptive_huffman_single_symbol() {
        let mut ah = AdaptiveHuffman::new(2);
        let msg = vec![0, 0, 0];
        let encoded = ah.encode(&msg).unwrap();
        let mut ah2 = AdaptiveHuffman::new(2);
        let decoded = ah2.decode(&encoded, msg.len());
        assert_eq!(decoded, Ok(msg));
    }

    #[test]
    fn test_canonical_huffman() {
        let code_lengths = vec![(b'a', 2), (b'b', 2), (b'c', 3), (b'd', 3), (b'e', 3)];
        let canon = CanonicalHuffman::from_lengths(&code_lengths).unwrap();
        let codes = canon.codes();
        // Verify canonical ordering: shorter codes are lexicographically smaller
        assert_eq!(codes[&b'a'], vec![0, 0]);
        assert_eq!(codes[&b'b'], vec![0, 1]);
    }

    #[test]
    fn test_canonical_roundtrip() {
        let code_lengths = vec![(b'a', 1), (b'b', 2), (b'c', 3), (b'd', 3)];
        let canon = CanonicalHuffman::from_lengths(&code_lengths).unwrap();
        let msg = vec![b'a', b'b', b'c', b'd', b'a', b'a'];
        let encoded: Vec<u8> = msg
            .iter()
            .flat_map(|&s| canon.codes().get(&s).unwrap().clone())
            .collect();
        let decoded = canon.decode(&encoded).unwrap();
        assert_eq!(decoded, msg);
    }

    #[test]
    fn test_kraft_inequality_valid() {
        let code_lengths = vec![1, 2, 3, 3];
        assert!(verify_kraft_inequality(&code_lengths));
    }

    #[test]
    fn test_kraft_inequality_invalid() {
        // 2 bits for 3 symbols = 3/4 <= 1 is fine, so let's make it invalid
        let code_lengths = vec![1, 1, 1]; // 3 codes of length 1, but only 2 slots
        assert!(!verify_kraft_inequality(&code_lengths));
    }

    #[test]
    fn test_kraft_inequality_exact() {
        let code_lengths = vec![1, 2, 2]; // 1/2 + 1/4 + 1/4 = 1
        assert!(verify_kraft_inequality(&code_lengths));
    }

    #[test]
    fn test_entropy_result() {
        let probs = vec![0.25, 0.75];
        let result = EntropyResult::from_probabilities(&probs);
        assert!((result.shannon - 0.8112781244591329).abs() < 1e-6);
        assert!(result.is_valid());
    }
}
