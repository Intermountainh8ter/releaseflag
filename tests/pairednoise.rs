use releaseflag::pairednoise::{flip_key, paired_noise_sim};

#[test]
fn deterministic() {
    let a = paired_noise_sim(50, 7, &[0.0, 0.05], 200, 0.1, 0.05);
    let b = paired_noise_sim(50, 7, &[0.0, 0.05], 200, 0.1, 0.05);
    assert_eq!(a, b);
}

#[test]
fn key_format() {
    assert_eq!(flip_key(0.05), "e_0.05");
}

#[test]
fn flipping_hits_fixed_gate_not_paired() {
    let r = paired_noise_sim(400, 7, &[0.0, 0.1], 1000, 0.1, 0.05);
    let m = &r.false_block_rate_by_flip;
    assert!(m["e_0.1"].fixed_z > m["e_0"].fixed_z + 0.3);
    assert!(m["e_0.1"].paired_z < 0.15);
}
