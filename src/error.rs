//! Why input was refused.

/// An impossible or unsupported input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HuffmanError {
    /// There are no symbols.
    Empty,
    /// A symbol appears twice.
    DuplicateSymbol,
    /// A symbol is not in the alphabet.
    UnknownSymbol,
    /// The code lengths do not fit a prefix-free code, or one is 0 or above 255.
    BadLengths,
    /// The bits do not decode to the requested symbols.
    BadBits,
    /// A probability is negative or not finite, or they do not sum to 1.
    BadProbabilities,
    /// The alphabet, message or weights are too large.
    TooLarge,
}

impl std::fmt::Display for HuffmanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Empty => "no symbols",
            Self::DuplicateSymbol => "a symbol appears twice",
            Self::UnknownSymbol => "symbol not in the alphabet",
            Self::BadLengths => "code lengths do not give a prefix-free code",
            Self::BadBits => "the bits do not decode",
            Self::BadProbabilities => "not a probability distribution",
            Self::TooLarge => "input too large",
        })
    }
}

impl std::error::Error for HuffmanError {}
