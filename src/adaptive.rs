//! Adaptive Huffman coding.
//!
//! Before each symbol, a Huffman code is built from the counts seen so far
//! (every symbol starts at 1). The decoder keeps the same counts, so no table
//! is sent. This rebuilds the code each time rather than updating a tree in
//! place (FGK or Vitter), so it costs O(A log A) per symbol for alphabet A.

use crate::HuffmanError;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Largest alphabet accepted.
pub const MAX_ALPHABET: usize = 65_536;
/// Largest `symbols * alphabet` in one call.
pub const MAX_WORK: usize = 100_000_000;

/// Adaptive Huffman coder.
#[derive(Debug, Clone)]
pub struct AdaptiveHuffman {
    alphabet_size: usize,
    /// Count per symbol, starting at 1.
    freq: Vec<u64>,
}

/// Child links of a Huffman tree: nodes below `n` are leaves; the root is last.
fn tree(freq: &[u64]) -> Vec<[usize; 2]> {
    let mut children = vec![[0; 2]; freq.len()];
    let mut heap: BinaryHeap<Reverse<(u64, usize)>> = freq
        .iter()
        .enumerate()
        .map(|(i, &f)| Reverse((f, i)))
        .collect();
    // One symbol still needs a bit, so that the decoder can count it.
    if freq.len() == 1 {
        children.push([0, 0]);
    }
    while heap.len() > 1 {
        if let (Some(Reverse(a)), Some(Reverse(b))) = (heap.pop(), heap.pop()) {
            heap.push(Reverse((a.0.saturating_add(b.0), children.len())));
            children.push([a.1, b.1]);
        }
    }
    children
}

impl AdaptiveHuffman {
    /// Create a new adaptive Huffman coder with the given alphabet size.
    /// An alphabet above [`MAX_ALPHABET`] makes every call fail.
    pub fn new(alphabet_size: usize) -> Self {
        let kept = if alphabet_size > MAX_ALPHABET {
            0
        } else {
            alphabet_size
        };
        Self {
            alphabet_size,
            freq: vec![1; kept],
        }
    }

    fn check(&self, symbols: usize) -> Result<(), HuffmanError> {
        if self.alphabet_size == 0 {
            return Err(HuffmanError::Empty);
        }
        let work = symbols.checked_mul(self.alphabet_size);
        if self.alphabet_size > MAX_ALPHABET || work.is_none_or(|w| w > MAX_WORK) {
            return Err(HuffmanError::TooLarge);
        }
        Ok(())
    }

    /// Encode a message into bits (one `u8` of 0 or 1 each).
    /// On an error the counts are unchanged.
    pub fn encode(&mut self, message: &[usize]) -> Result<Vec<u8>, HuffmanError> {
        self.check(message.len())?;
        if message.iter().any(|&s| s >= self.alphabet_size) {
            return Err(HuffmanError::UnknownSymbol);
        }
        let mut output = Vec::new();
        for &sym in message {
            let children = tree(&self.freq);
            let mut parent = vec![(0, 0u8); children.len()];
            for (node, pair) in children.iter().enumerate().skip(self.freq.len()) {
                parent[pair[0]] = (node, 0);
                parent[pair[1]] = (node, 1);
            }
            let start = output.len();
            if self.freq.len() == 1 {
                output.push(0);
            } else {
                let mut node = sym;
                while node != children.len() - 1 {
                    output.push(parent[node].1);
                    node = parent[node].0;
                }
                output[start..].reverse();
            }
            self.freq[sym] = self.freq[sym].saturating_add(1);
        }
        Ok(output)
    }

    /// Decode exactly `n` symbols that use up all of `bits`.
    /// On an error the counts are unchanged.
    pub fn decode(&mut self, bits: &[u8], n: usize) -> Result<Vec<usize>, HuffmanError> {
        self.check(n)?;
        // Every symbol takes at least one bit.
        if n > bits.len() {
            return Err(HuffmanError::BadBits);
        }
        let mut freq = self.freq.clone();
        let mut bits = bits.iter();
        let mut result = Vec::with_capacity(n);
        for _ in 0..n {
            let children = tree(&freq);
            let mut node = children.len() - 1;
            while node >= freq.len() {
                match bits.next() {
                    Some(&b @ 0..=1) if b == 0 || freq.len() > 1 => {
                        node = children[node][usize::from(b)]
                    }
                    _ => return Err(HuffmanError::BadBits),
                }
            }
            freq[node] = freq[node].saturating_add(1);
            result.push(node);
        }
        if bits.next().is_some() {
            return Err(HuffmanError::BadBits);
        }
        self.freq = freq;
        Ok(result)
    }
}
