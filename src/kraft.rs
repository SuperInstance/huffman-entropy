//! Kraft inequality verification.
//!
//! Checks whether a set of code lengths satisfies the Kraft inequality:
//! Σ 2^(-l_i) ≤ 1, which is necessary and sufficient for a prefix-free code.

use crate::HuffmanError;

/// Verify the Kraft inequality for a set of code lengths.
///
/// Returns `true` if Σ 2^(-l_i) ≤ 1, computed exactly.
pub fn verify_kraft_inequality(code_lengths: &[usize]) -> bool {
    let mut sorted = code_lengths.to_vec();
    sorted.sort_unstable();
    // Free codewords at the current length; beyond the count left it cannot run out.
    let (mut free, mut length) = (1usize, 0usize);
    for (used, &l) in sorted.iter().enumerate() {
        let remaining = sorted.len() - used;
        while length < l && free < remaining {
            free *= 2;
            length += 1;
        }
        length = l;
        if free == 0 {
            return false;
        }
        free -= 1;
    }
    true
}

/// Compute the Kraft sum Σ 2^(-l_i) (in floating point).
pub fn kraft_sum(code_lengths: &[usize]) -> f64 {
    code_lengths
        .iter()
        .map(|&l| 2.0_f64.powi(-(l.min(2000) as i32)))
        .sum()
}

/// Code lengths of a Huffman code, which minimise the expected length.
///
/// A probability of 0 gets length 0 (no code). A single symbol gets length 1.
pub fn optimal_lengths(probs: &[f64]) -> Result<Vec<usize>, HuffmanError> {
    crate::entropy::check(probs)?;
    let mut lengths = vec![0usize; probs.len()];
    // Each group is a subtree: its probability and the symbols in it.
    let mut groups: Vec<(f64, Vec<usize>)> = probs
        .iter()
        .enumerate()
        .filter(|(_, &p)| p > 0.0)
        .map(|(i, &p)| (p, vec![i]))
        .collect();
    if groups.len() > 4096 {
        return Err(HuffmanError::TooLarge);
    }
    if let [(_, only)] = groups.as_slice() {
        lengths[only[0]] = 1;
    }
    while groups.len() > 1 {
        groups.sort_by(|a, b| b.0.total_cmp(&a.0));
        if let (Some(mut a), Some(b)) = (groups.pop(), groups.pop()) {
            a.0 += b.0;
            a.1.extend(b.1);
            a.1.iter().for_each(|&i| lengths[i] += 1);
            groups.push(a);
        }
    }
    Ok(lengths)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kraft_sum() {
        let lengths = vec![1, 2, 2];
        let sum = kraft_sum(&lengths);
        assert!((sum - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_optimal_lengths() {
        let probs = vec![0.5, 0.25, 0.125, 0.125];
        let lengths = optimal_lengths(&probs).unwrap();
        assert!(verify_kraft_inequality(&lengths));
    }
}
