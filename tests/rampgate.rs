use releaseflag::rampgate::{delta_key, ramp_gate_sim, z_for_tail};

#[test]
fn deterministic() {
    let a = ramp_gate_sim(20, 7, &[0.0, 0.04], 2000, 0.06);
    let b = ramp_gate_sim(20, 7, &[0.0, 0.04], 2000, 0.06);
    assert_eq!(a, b);
}

#[test]
fn key_format() {
    assert_eq!(delta_key(0.02), "0.02");
}

#[test]
fn z_critical_bonferroni() {
    assert!((z_for_tail(0.0125) - 2.2414).abs() < 1e-2);
    assert!((z_for_tail(0.05) - 1.6449).abs() < 1e-2);
}

#[test]
fn bigger_regression_caught_earlier() {
    let r = ramp_gate_sim(200, 7, &[0.0, 0.04], 5000, 0.06);
    let s = &r.summary;
    assert!(s["share_caught_before_25pct_exposure_delta_0.04"] > s["share_caught_before_25pct_exposure_delta_0.00"]);
}
