use releaseflag::judgekappa::{accuracy_for_kappa, judge_kappa_sim, kappa_key, kappa_of};

#[test]
fn deterministic() {
    let a = judge_kappa_sim(30, 7, &[0.13, 0.8], 200, 0.06, 0.10);
    let b = judge_kappa_sim(30, 7, &[0.13, 0.8], 200, 0.06, 0.10);
    assert_eq!(a, b);
}

#[test]
fn key_format() {
    assert_eq!(kappa_key(0.3), "0.30");
}

#[test]
fn accuracy_inverts_kappa() {
    let a = accuracy_for_kappa(0.5, 0.08);
    assert!((kappa_of(a, 0.08) - 0.5).abs() < 1e-9);
    assert!(a > 0.5 && a < 1.0);
}

#[test]
fn low_kappa_hides_regression() {
    let r = judge_kappa_sim(300, 7, &[0.13, 0.8], 1000, 0.06, 0.10);
    let m = &r.false_pass_rate_by_kappa;
    assert!(m["0.13"]["judge_paired"] > m["0.80"]["judge_paired"]);
}
