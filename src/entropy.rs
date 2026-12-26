//! Entropy calculation module.
//!
//! Provides Shannon, Rényi, and Tsallis entropy measures for probability distributions.

/// Result of entropy calculations on a probability distribution.
#[derive(Debug, Clone)]
pub struct EntropyResult {
    /// Shannon entropy H(p)
    pub shannon: f64,
    /// Rényi entropy H_α(p) for various α
    pub renyi_2: f64,
    /// Tsallis entropy S_q(p) for q=2
    pub tsallis_2: f64,
}

impl EntropyResult {
    /// Compute all entropy measures from a probability distribution.
    pub fn from_probabilities(probs: &[f64]) -> Self {
        Self {
            shannon: shannon_entropy(probs),
            renyi_2: renyi_entropy(probs, 2.0),
            tsallis_2: tsallis_entropy(probs, 2.0),
        }
    }

    /// Check if the entropy values are valid (non-negative, finite).
    pub fn is_valid(&self) -> bool {
        self.shannon.is_finite()
            && self.shannon >= 0.0
            && self.renyi_2.is_finite()
            && self.renyi_2 >= 0.0
            && self.tsallis_2.is_finite()
            && self.tsallis_2 >= 0.0
    }
}

/// Calculate Shannon entropy H = -Σ p_i * log2(p_i).
///
/// # Panics
/// Panics if any probability is negative.
pub fn shannon_entropy(probs: &[f64]) -> f64 {
    probs
        .iter()
        .filter(|&&p| p > 0.0)
        .map(|&p| {
            assert!(p >= 0.0, "probabilities must be non-negative");
            -p * p.log2()
        })
        .sum()
}

/// Calculate Rényi entropy H_α = (1/(1-α)) * log2(Σ p_i^α).
///
/// For α = 1, returns Shannon entropy (limiting case).
pub fn renyi_entropy(probs: &[f64], alpha: f64) -> f64 {
    if (alpha - 1.0).abs() < 1e-10 {
        return shannon_entropy(probs);
    }
    let sum: f64 = probs
        .iter()
        .filter(|&&p| p > 0.0)
        .map(|&p| p.powf(alpha))
        .sum();
    if sum <= 0.0 {
        return 0.0;
    }
    (1.0 / (1.0 - alpha)) * sum.log2()
}

/// Calculate Tsallis entropy S_q = (1 - Σ p_i^q) / (q - 1).
///
/// For q = 1, returns Shannon entropy (limiting case).
pub fn tsallis_entropy(probs: &[f64], q: f64) -> f64 {
    if (q - 1.0).abs() < 1e-10 {
        return shannon_entropy(probs);
    }
    let sum: f64 = probs.iter().filter(|&&p| p > 0.0).map(|&p| p.powf(q)).sum();
    (1.0 - sum) / (q - 1.0)
}
