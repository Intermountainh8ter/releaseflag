use releaseflag::fixedfloor::fixed_floor_sim;

#[test]
fn deterministic() {
    assert_eq!(fixed_floor_sim(50, 7), fixed_floor_sim(50, 7));
}

#[test]
fn rates_are_shares() {
    let r = fixed_floor_sim(100, 3);
    for g in [r.fixed_floor, r.delta_baseline, r.paired_rerun] {
        for v in [
            g.planted_regression_pass_rate_low_noise,
            g.planted_regression_pass_rate_high_noise,
            g.unchanged_false_block_rate_low_noise,
            g.unchanged_false_block_rate_high_noise,
        ] {
            assert!((0.0..=1.0).contains(&v));
        }
    }
}

#[test]
fn noise_raises_fixed_floor_false_blocks() {
    let r = fixed_floor_sim(1000, 7).fixed_floor;
    assert!(r.unchanged_false_block_rate_high_noise > r.unchanged_false_block_rate_low_noise);
}
