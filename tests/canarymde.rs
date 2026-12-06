use releaseflag::canaryhold::critical_b;
use releaseflag::canarymde::{canary_mde, rejection_rate};

#[test]
fn deterministic() {
    let a = canary_mde(50, 7, &[(100, 0.2)], 0.01, 0.05, 0.8);
    let b = canary_mde(50, 7, &[(100, 0.2)], 0.01, 0.05, 0.8);
    assert_eq!(a, b);
}

#[test]
fn zero_drop_rarely_rejects_and_large_drop_usually_does() {
    let crit: Vec<usize> = (0..=200).map(|m| critical_b(m, 0.05)).collect();
    let null = rejection_rate(1, 200, 0.2, 0.0, 400, &crit);
    let big = rejection_rate(1, 200, 0.2, 0.15, 400, &crit);
    assert!(null < 0.06);
    assert!(big > 0.9);
}

#[test]
fn mde_shrinks_with_n_and_reports_found_drop_at_target() {
    let r = canary_mde(200, 7, &[(100, 0.2), (400, 0.2)], 0.01, 0.05, 0.8);
    let small = r.grid[0].min_detectable_drop.unwrap();
    let large = r.grid[1].min_detectable_drop.unwrap();
    assert!(small > large);
    assert!(r.grid[0].rejection_rate.unwrap() >= 0.8);
}

#[test]
fn none_when_grid_cannot_reach_target() {
    let r = canary_mde(50, 7, &[(10, 0.2)], 0.05, 0.05, 0.8);
    assert_eq!(r.grid[0].min_detectable_drop, None);
}
