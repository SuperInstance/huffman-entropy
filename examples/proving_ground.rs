use huffman_entropy::*;
fn main() {
    let h = shannon_entropy(&[0.25, 0.25, 0.25, 0.25]);
    let tree = build_huffman_tree(&[(b'a', 5), (b'b', 9), (b'c', 12), (b'd', 13)]).unwrap();
    let codes = tree.codes();
    let msg = vec![b'a', b'b', b'c'];
    let encoded: Vec<u8> = msg
        .iter()
        .flat_map(|s| codes.get(s).unwrap().clone())
        .collect();
    let decoded = tree.decode(&encoded).unwrap();
    assert_eq!(decoded, msg);
    assert!(verify_kraft_inequality(&[1, 2, 3, 3]));
    let checksum = ((h * 1e9).round() as i64) + encoded.len() as i64 * 1000 + codes.len() as i64;
    println!(
        "PROVING huffman-entropy entropy={:.9} encoded_bits={} codes={} checksum={}",
        h,
        encoded.len(),
        codes.len(),
        checksum
    );
}
