//! Entropy calculation module.
//!
//! Provides Shannon, Rényi, and Tsallis entropy measures for probability distributions.

use crate::HuffmanError;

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

/// Every value finite and not negative, and the sum 1 (to within 1e-9).
pub(crate) fn check(probs: &[f64]) -> Result<(), HuffmanError> {
    if probs.is_empty() {
        return Err(HuffmanError::Empty);
    }
    let sum: f64 = probs.iter().sum();
    let ok = probs.iter().all(|p| *p >= 0.0) && (sum - 1.0).abs() <= 1e-9;
    ok.then_some(()).ok_or(HuffmanError::BadProbabilities)
}

/// Calculate Shannon entropy H = -Σ p_i * log2(p_i).
///
/// NaN if `probs` is not a probability distribution. An empty slice gives 0.
pub fn shannon_entropy(probs: &[f64]) -> f64 {
    if check(probs).is_err() {
        return f64::NAN;
    }
    probs
        .iter()
        .filter(|&&p| p > 0.0)
        .fold(0.0, |h, &p| h - p * p.log2())
}

/// log2 of Σ p_i^a over the positive p_i, without underflow or overflow.
fn log2_power_sum(probs: &[f64], a: f64) -> f64 {
    let logs: Vec<f64> = probs
        .iter()
        .filter(|&&p| p > 0.0)
        .map(|p| a * p.log2())
        .collect();
    let top = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    top + logs.iter().map(|l| (l - top).exp2()).sum::<f64>().log2()
}

/// Calculate Rényi entropy H_α = (1/(1-α)) * log2(Σ p_i^α), over p_i > 0.
///
/// For α = 1, returns Shannon entropy (limiting case); for α = +∞, the
/// min-entropy. NaN for α < 0 or NaN, or an input that is not a distribution.
pub fn renyi_entropy(probs: &[f64], alpha: f64) -> f64 {
    if alpha.is_nan() || alpha < 0.0 || (check(probs).is_err()) {
        return f64::NAN;
    }
    if (alpha - 1.0).abs() < 1e-10 {
        return shannon_entropy(probs);
    }
    if alpha == f64::INFINITY {
        return -probs.iter().copied().fold(0.0, f64::max).log2();
    }
    log2_power_sum(probs, alpha) / (1.0 - alpha)
}

/// Calculate Tsallis entropy S_q = (1 - Σ p_i^q) / (q - 1), over p_i > 0.
///
/// For q = 1 this is the entropy in nats, the limit of the formula.
/// NaN for a `q` that is not finite or an input that is not a distribution.
pub fn tsallis_entropy(probs: &[f64], q: f64) -> f64 {
    if !q.is_finite() || (check(probs).is_err()) {
        return f64::NAN;
    }
    if (q - 1.0).abs() < 1e-10 {
        return shannon_entropy(probs) * std::f64::consts::LN_2;
    }
    let sum: f64 = probs.iter().filter(|&&p| p > 0.0).map(|&p| p.powf(q)).sum();
    (1.0 - sum) / (q - 1.0)
}
