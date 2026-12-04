use releaseflag::noisygate::{flip_key, noisy_gate_sim};

#[test]
fn deterministic() {
    let a = noisy_gate_sim(50, 7, &[0.0, 0.05], 200, 5, 0.1, 0.15, 0.05);
    let b = noisy_gate_sim(50, 7, &[0.0, 0.05], 200, 5, 0.1, 0.15, 0.05);
    assert_eq!(a, b);
}

#[test]
fn key_format() {
    assert_eq!(flip_key(0.05), "e_0.05");
    assert_eq!(flip_key(0.0), "e_0");
}

#[test]
fn flipping_raises_false_blocks() {
    let r = noisy_gate_sim(300, 7, &[0.0, 0.1], 1000, 5, 0.1, 0.15, 0.05);
    let m = &r.false_block_rate_by_flip;
    assert!(m["e_0.1"].eprocess > m["e_0"].eprocess);
}
