//! Huffman tree construction and optimal coding.
//!
//! Builds optimal prefix-free codes from symbol frequencies.

use crate::HuffmanError;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

/// A node in the Huffman tree.
#[derive(Debug, Clone)]
pub enum Node {
    Leaf {
        symbol: u8,
        weight: u64,
    },
    Internal {
        left: Box<Node>,
        right: Box<Node>,
        weight: u64,
    },
}

impl Node {
    /// Get the weight of this node.
    pub fn weight(&self) -> u64 {
        match self {
            Node::Leaf { weight, .. } | Node::Internal { weight, .. } => *weight,
        }
    }

    /// Get all symbols in this subtree.
    pub fn symbols(&self) -> Vec<u8> {
        match self {
            Node::Leaf { symbol, .. } => vec![*symbol],
            Node::Internal { left, right, .. } => {
                let mut s = left.symbols();
                s.extend(right.symbols());
                s
            }
        }
    }
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.weight() == other.weight()
    }
}

impl Eq for Node {}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        // Max-heap: we want min-weight first
        other.weight().cmp(&self.weight())
    }
}

/// A Huffman code: maps symbols to bit sequences.
pub type HuffmanCode = BTreeMap<u8, Vec<u8>>;

/// A complete Huffman tree with encoding/decoding capabilities.
#[derive(Debug, Clone)]
pub struct HuffmanTree {
    root: Node,
}

impl HuffmanTree {
    /// Generate code table from the tree.
    pub fn codes(&self) -> HuffmanCode {
        let mut codes = HuffmanCode::new();
        Self::build_codes(&self.root, &mut Vec::new(), &mut codes);
        codes
    }

    fn build_codes(node: &Node, prefix: &mut Vec<u8>, codes: &mut HuffmanCode) {
        match node {
            Node::Leaf { symbol, .. } => {
                if prefix.is_empty() {
                    prefix.push(0);
                }
                codes.insert(*symbol, prefix.clone());
            }
            Node::Internal { left, right, .. } => {
                prefix.push(0);
                Self::build_codes(left, prefix, codes);
                prefix.pop();
                prefix.push(1);
                Self::build_codes(right, prefix, codes);
                prefix.pop();
            }
        }
    }

    /// Decode a bit sequence back to symbols.
    /// `None` if a value is not 0 or 1, or the bits stop inside a code.
    pub fn decode(&self, bits: &[u8]) -> Option<Vec<u8>> {
        let mut result = Vec::new();
        let mut current = &self.root;

        for &bit in bits {
            if bit > 1 {
                return None;
            }
            current = match current {
                // A tree of one symbol: its code is a single 0.
                Node::Leaf { .. } if bit == 0 => current,
                Node::Leaf { .. } => return None,
                Node::Internal { left, right, .. } => {
                    if bit == 0 {
                        left
                    } else {
                        right
                    }
                }
            };

            if let Node::Leaf { symbol, .. } = current {
                result.push(*symbol);
                current = &self.root;
            }
        }

        std::ptr::eq(current, &self.root).then_some(result)
    }
}

/// Build a Huffman tree from symbol-frequency pairs.
/// Symbols must be distinct, and the weights must sum to at most `u64::MAX`.
pub fn build_huffman_tree(symbols: &[(u8, u64)]) -> Result<HuffmanTree, HuffmanError> {
    let mut seen = BTreeSet::new();
    if !symbols.iter().all(|&(s, _)| seen.insert(s)) {
        return Err(HuffmanError::DuplicateSymbol);
    }
    symbols
        .iter()
        .try_fold(0u64, |total, &(_, w)| total.checked_add(w))
        .ok_or(HuffmanError::TooLarge)?;

    let mut heap: BinaryHeap<Node> = symbols
        .iter()
        .map(|&(s, w)| Node::Leaf {
            symbol: s,
            weight: w,
        })
        .collect();

    while heap.len() > 1 {
        if let (Some(a), Some(b)) = (heap.pop(), heap.pop()) {
            let weight = a.weight() + b.weight();
            heap.push(Node::Internal {
                left: Box::new(a),
                right: Box::new(b),
                weight,
            });
        }
    }

    let root = heap.pop().ok_or(HuffmanError::Empty)?;
    Ok(HuffmanTree { root })
}
