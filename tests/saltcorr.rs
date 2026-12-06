use releaseflag::saltcorr::*;

#[test]
fn chi2_known_value() {
    // independent table -> 0
    assert_eq!(chi2_2x2(25, 25, 25, 25), Some(0.0));
    // empty margin -> None
    assert_eq!(chi2_2x2(0, 0, 5, 5), None);
    // perfect association on n=100 -> chi2 = 100
    assert!((chi2_2x2(50, 0, 0, 50).unwrap() - 100.0).abs() < 1e-9);
}

#[test]
fn shared_salt_always_rejects() {
    assert!(pair_rejects(Scheme::SharedSalt, 25, 11, 11));
}

#[test]
fn deterministic() {
    let a = salt_corr_sim(3, 7);
    let b = salt_corr_sim(3, 7);
    assert_eq!(a, b);
    assert_eq!(a.len(), 12);
    assert_eq!(a[0].scheme, "per_flag_salt_splitmix64");
    assert_eq!(a[0].rollout_pct, 50);
}
