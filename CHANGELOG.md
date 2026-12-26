# Changelog

## 0.2.0

- The adaptive coder now builds Huffman codes from the counts seen so far; before, every
  symbol got a code of the same length.
- Canonical code lengths that cannot form a prefix-free code are refused.
- A single-symbol alphabet gets a one-bit code. Symbol 255 keeps its own code.
- Truncated input no longer decodes to a shorter message.
- Entropy of something that is not a distribution is NaN.
- `build_huffman_tree`, `optimal_lengths`, `AdaptiveHuffman::encode`/`decode` return `Result`.
