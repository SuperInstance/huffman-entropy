// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use huffman_entropy::{build_huffman_tree, shannon_entropy, verify_kraft_inequality};
    assert_eq!(shannon_entropy(&[0.25, 0.25, 0.25, 0.25]), 2.0);
    let tree = build_huffman_tree(&[(b'a', 5), (b'b', 9), (b'c', 12)]).unwrap();
    assert!(verify_kraft_inequality(&[1, 2, 3, 3])); let _ = tree.codes();
}
