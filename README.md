# huffman-entropy

## Install

```sh
cargo add huffman-entropy
```

Or in `Cargo.toml`:

```toml
[dependencies]
huffman-entropy = "0.2.1"
```

Docs: https://docs.rs/huffman-entropy · crates.io: https://crates.io/crates/huffman-entropy

Huffman coding with optimal/adaptive variants, entropy calculation (Shannon, Rényi, Tsallis), Kraft inequality verification, and canonical Huffman codes — all in pure Rust with no external dependencies.

## Features

- **Shannon entropy**: `H = -Σ p_i log₂(p_i)`
- **Rényi entropy**: Generalized entropy with parameter α
- **Tsallis entropy**: Non-extensive entropy with parameter q
- **Optimal Huffman coding**: Build minimum-redundancy prefix-free codes
- **Adaptive Huffman**: Dynamic coding that updates with each symbol
- **Canonical Huffman**: Deterministic code construction from lengths
- **Kraft inequality**: Verify prefix-free code validity

## Usage

```rust
use huffman_entropy::*;

// Entropy calculation
let probs = vec![0.25, 0.25, 0.25, 0.25];
let h = shannon_entropy(&probs); // 2.0 bits

// Build Huffman tree
let symbols = vec![(b'a', 5), (b'b', 9), (b'c', 12), (b'd', 13)];
let tree = build_huffman_tree(&symbols).unwrap();
let codes = tree.codes();

// Encode and decode
let msg = vec![b'a', b'b', b'c'];
let encoded: Vec<u8> = msg.iter()
    .flat_map(|&s| codes.get(&s).unwrap().clone())
    .collect();
let decoded = tree.decode(&encoded).unwrap();

// Kraft inequality
let lengths = vec![1, 2, 3, 3];
assert!(verify_kraft_inequality(&lengths));
```

## Errors

Bad input is refused. Building, coding and decoding return `HuffmanError` or `None`;
the entropy functions return NaN for anything that is not a probability distribution,
including an empty one. The adaptive coder rebuilds its tree after every symbol and
limits alphabet size and total work.

## Version history

See CHANGELOG.md; published versions are on crates.io (see crates.io).

## Related crates

- [lau-information-geometry](https://crates.io/crates/lau-information-geometry) — Fisher information, natural gradient and exponential families; geodesics and Fisher-Rao distance for the 1-D normal family only
- [ternary-tensor](https://crates.io/crates/ternary-tensor) — Tensor operations for ternary multi-dimensional arrays

## License

MIT
