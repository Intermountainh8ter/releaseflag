use releaseflag::judgedrift::{judge_drift_sim, sd_key};

#[test]
fn deterministic() {
    let a = judge_drift_sim(50, 7, &[0.0, 0.01], 200, 0.1, 0.05);
    let b = judge_drift_sim(50, 7, &[0.0, 0.01], 200, 0.1, 0.05);
    assert_eq!(a, b);
}

#[test]
fn key_format() {
    assert_eq!(sd_key(0.01), "sd_0.01");
}

#[test]
fn offset_hits_cross_day_not_same_run() {
    let r = judge_drift_sim(600, 7, &[0.0, 0.02], 1000, 0.1, 0.05);
    let m = &r.false_block_rate_by_offset_sd;
    assert!(m["sd_0.02"].cross_day_z > m["sd_0"].cross_day_z + 0.15);
    assert!(m["sd_0.02"].same_run_z < 0.12);
}
