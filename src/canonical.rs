//! Canonical Huffman code construction.
//!
//! Builds canonical Huffman codes from code length specifications,
//! ensuring a unique and deterministic code assignment.

use std::collections::BTreeMap;

/// A canonical Huffman code table.
#[derive(Debug, Clone)]
pub struct CanonicalHuffman {
    /// Maps symbol to code bits.
    codes: BTreeMap<u8, Vec<u8>>,
    /// Maps code bits back to symbol, for decoding.
    decode_map: Vec<(Vec<u8>, u8)>,
}

impl CanonicalHuffman {
    /// Build canonical codes from (symbol, code_length) pairs.
    ///
    /// Assigns codes in canonical order: sorted by length, then by symbol value.
    pub fn from_lengths(lengths: &[(u8, usize)]) -> Self {
        let mut sorted: Vec<(u8, usize)> = lengths.to_vec();
        sorted.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));

        let mut codes = BTreeMap::new();
        let mut decode_map = Vec::new();

        let mut code: u64 = 0;
        let mut prev_len = 0usize;

        for &(sym, len) in &sorted {
            if prev_len > 0 {
                code += 1;
            }
            code <<= len - prev_len;

            let bits: Vec<u8> = (0..len)
                .rev()
                .map(|i| ((code >> i) & 1) as u8)
                .collect();

            codes.insert(sym, bits.clone());
            decode_map.push((bits, sym));
            prev_len = len;
        }

        Self { codes, decode_map }
    }

    /// Get the code table (symbol → bits).
    pub fn codes(&self) -> &BTreeMap<u8, Vec<u8>> {
        &self.codes
    }

    /// Decode a bit sequence to symbols.
    pub fn decode(&self, bits: &[u8]) -> Option<Vec<u8>> {
        let mut result = Vec::new();
        let mut pos = 0;

        while pos < bits.len() {
            let mut found = false;
            for (code, sym) in &self.decode_map {
                if pos + code.len() <= bits.len() && &bits[pos..pos + code.len()] == code.as_slice() {
                    result.push(*sym);
                    pos += code.len();
                    found = true;
                    break;
                }
            }
            if !found {
                return None;
            }
        }

        Some(result)
    }
}
