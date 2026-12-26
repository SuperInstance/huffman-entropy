//! Huffman tree construction and optimal coding.
//!
//! Builds optimal prefix-free codes from symbol frequencies.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};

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
    pub fn decode(&self, bits: &[u8]) -> Option<Vec<u8>> {
        let mut result = Vec::new();
        let mut current = &self.root;

        for &bit in bits {
            current = match current {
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

        // If we ended exactly at a leaf (single symbol tree case)
        if let Node::Leaf { .. } = current {
            // handle single-symbol tree
        }

        if !matches!(current, Node::Leaf { .. }) && !result.is_empty() {
            // We stopped in the middle of the tree — check if we're back at root
        }

        Some(result)
    }
}

/// Build a Huffman tree from symbol-frequency pairs.
pub fn build_huffman_tree(symbols: &[(u8, u64)]) -> HuffmanTree {
    assert!(!symbols.is_empty(), "need at least one symbol");

    let mut heap: BinaryHeap<Node> = symbols
        .iter()
        .map(|&(s, w)| Node::Leaf {
            symbol: s,
            weight: w,
        })
        .collect();

    if heap.len() == 1 {
        let node = heap.pop().unwrap();
        return HuffmanTree {
            root: Node::Internal {
                left: Box::new(node),
                right: Box::new(Node::Leaf {
                    symbol: 255,
                    weight: 0,
                }),
                weight: 0,
            },
        };
    }

    while heap.len() > 1 {
        let a = heap.pop().unwrap();
        let b = heap.pop().unwrap();
        let wt_a = a.weight();
        let wt_b = b.weight();
        heap.push(Node::Internal {
            left: Box::new(a),
            right: Box::new(b),
            weight: wt_a + wt_b,
        });
    }

    HuffmanTree {
        root: heap.pop().unwrap(),
    }
}
