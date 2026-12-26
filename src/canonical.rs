//! Canonical Huffman code construction.
//!
//! Builds canonical Huffman codes from code length specifications,
//! ensuring a unique and deterministic code assignment.

use crate::HuffmanError;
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
    /// Lengths must be 1 to 255 and satisfy the Kraft inequality.
    pub fn from_lengths(lengths: &[(u8, usize)]) -> Result<Self, HuffmanError> {
        let mut sorted: Vec<(u8, usize)> = lengths.to_vec();
        sorted.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));

        let mut codes = BTreeMap::new();
        let mut decode_map = Vec::new();
        let mut code: Vec<u8> = Vec::new();

        for &(sym, len) in &sorted {
            if len == 0 || len > 255 {
                return Err(HuffmanError::BadLengths);
            }
            if !decode_map.is_empty() {
                // Add one. Running out of codes of this length is an error.
                let zero = code
                    .iter()
                    .rposition(|&b| b == 0)
                    .ok_or(HuffmanError::BadLengths)?;
                code[zero] = 1;
                code[zero + 1..].fill(0);
            }
            code.resize(len, 0);
            if codes.insert(sym, code.clone()).is_some() {
                return Err(HuffmanError::DuplicateSymbol);
            }
            decode_map.push((code.clone(), sym));
        }

        Ok(Self { codes, decode_map })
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
                if pos + code.len() <= bits.len() && &bits[pos..pos + code.len()] == code.as_slice()
                {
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
