//! Kraft inequality verification.
//!
//! Checks whether a set of code lengths satisfies the Kraft inequality:
//! Σ 2^(-l_i) ≤ 1, which is necessary and sufficient for a prefix-free code.

/// Verify the Kraft inequality for a set of code lengths.
///
/// Returns `true` if Σ 2^(-l_i) ≤ 1.
pub fn verify_kraft_inequality(code_lengths: &[usize]) -> bool {
    let sum: f64 = code_lengths
        .iter()
        .map(|&l| 2.0_f64.powi(-(l as i32)))
        .sum();
    sum <= 1.0 + 1e-10
}

/// Compute the Kraft sum Σ 2^(-l_i).
pub fn kraft_sum(code_lengths: &[usize]) -> f64 {
    code_lengths
        .iter()
        .map(|&l| 2.0_f64.powi(-(l as i32)))
        .sum()
}

/// Find optimal code lengths that minimize expected length subject to Kraft inequality.
///
/// Uses a simple approach: assign length ⌈-log2(p)⌉ for each probability.
pub fn optimal_lengths(probs: &[f64]) -> Vec<usize> {
    probs
        .iter()
        .map(|&p| {
            if p <= 0.0 {
                0
            } else {
                (-p.log2()).ceil() as usize
            }
        })
        .collect()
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
        let lengths = optimal_lengths(&probs);
        assert!(verify_kraft_inequality(&lengths));
    }
}
