//! Adaptive Huffman coding.
//!
//! Implements a dynamic Huffman coder that updates the tree as symbols are processed.

/// Adaptive Huffman coder using a simplified FGK-like algorithm.
#[derive(Debug, Clone)]
pub struct AdaptiveHuffman {
    alphabet_size: usize,
    /// Frequency counts per symbol.
    freq: Vec<u64>,
}

impl AdaptiveHuffman {
    /// Create a new adaptive Huffman coder with the given alphabet size.
    pub fn new(alphabet_size: usize) -> Self {
        Self {
            alphabet_size,
            freq: vec![0; alphabet_size],
        }
    }

    /// Encode a message, returning a bit sequence.
    ///
    /// Uses a simple scheme: as frequencies update, rebuild codes.
    /// For each symbol, encode it using current codes, then update frequency.
    pub fn encode(&mut self, message: &[usize]) -> Vec<u8> {
        let mut output = Vec::new();
        for &sym in message {
            assert!(sym < self.alphabet_size, "symbol out of range");
            let codes = self.current_codes();
            if let Some(code) = codes.get(sym) {
                output.extend_from_slice(code);
            }
            self.freq[sym] += 1;
        }
        output
    }

    /// Decode a bit sequence of `n` symbols.
    pub fn decode(&mut self, bits: &[u8], n: usize) -> Vec<usize> {
        let mut result = Vec::with_capacity(n);
        let mut pos = 0;

        for _ in 0..n {
            let codes = self.current_codes();
            // Try each symbol
            let mut found = false;
            for sym in 0..self.alphabet_size {
                if let Some(code) = codes.get(sym) {
                    if pos + code.len() <= bits.len()
                        && &bits[pos..pos + code.len()] == code.as_slice()
                    {
                        result.push(sym);
                        pos += code.len();
                        self.freq[sym] += 1;
                        found = true;
                        break;
                    }
                }
            }
            if !found {
                // Fallback: decode by tree walking
                if let Some(sym) = self.decode_one(bits, &mut pos) {
                    result.push(sym);
                    self.freq[sym] += 1;
                }
            }
        }

        result
    }

    fn decode_one(&self, bits: &[u8], pos: &mut usize) -> Option<usize> {
        // Build a tree and walk it
        let codes = self.current_codes();
        for len in 1..=bits.len() - *pos {
            let candidate = &bits[*pos..*pos + len];
            for sym in 0..self.alphabet_size {
                if let Some(code) = codes.get(sym) {
                    if code == candidate {
                        *pos += len;
                        return Some(sym);
                    }
                }
            }
        }
        None
    }

    fn current_codes(&self) -> Vec<Vec<u8>> {
        let total: u64 = self.freq.iter().sum();
        if total == 0 {
            // Assign equal-length codes
            let bits = if self.alphabet_size <= 1 {
                0
            } else {
                self.alphabet_size.ilog2() as usize + 1
            };
            return (0..self.alphabet_size)
                .map(|i| {
                    let mut code = Vec::new();
                    for b in (0..bits).rev() {
                        code.push(((i >> b) & 1) as u8);
                    }
                    if code.is_empty() {
                        code.push(0);
                    }
                    code
                })
                .collect();
        }

        // Build Huffman codes from current frequencies
        // Simple approach: assign shorter codes to higher frequency symbols
        let mut indexed: Vec<(usize, u64)> = self
            .freq
            .iter()
            .enumerate()
            .filter(|(_, &f)| f > 0 || total == 0)
            .map(|(i, &f)| (i, f.max(1)))
            .collect();

        // Symbols with zero frequency get minimum weight
        if indexed.len() == self.alphabet_size {
            // all have freq > 0 or were clamped
        } else {
            indexed = (0..self.alphabet_size)
                .map(|i| (i, self.freq.get(i).copied().unwrap_or(0).max(1)))
                .collect();
        }

        indexed.sort_by_key(|b| std::cmp::Reverse(b.1));

        // Assign codes: most frequent gets shortest
        let mut codes = vec![vec![]; self.alphabet_size];
        let max_bits = if indexed.len() <= 1 {
            1
        } else {
            (indexed.len() as f64).log2().ceil() as usize
        };

        for (rank, &(sym, _)) in indexed.iter().enumerate() {
            let mut code = Vec::new();
            let mut r = rank;
            for _ in 0..max_bits {
                code.push((r & 1) as u8);
                r >>= 1;
            }
            code.reverse();
            if code.is_empty() {
                code.push(0);
            }
            codes[sym] = code;
        }
        codes
    }
}
