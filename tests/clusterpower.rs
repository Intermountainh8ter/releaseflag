use releaseflag::clusterpower::{cluster_power_sim, rho_key};

#[test]
fn deterministic() {
    let a = cluster_power_sim(50, 7, &[0.0, 0.3], 100, 20, 0.3, 1.645);
    let b = cluster_power_sim(50, 7, &[0.0, 0.3], 100, 20, 0.3, 1.645);
    assert_eq!(a, b);
}

#[test]
fn key_format() {
    assert_eq!(rho_key(0.3), "0.3");
    assert_eq!(rho_key(0.0), "0");
}

#[test]
fn correlation_inflates_naive_not_adjusted() {
    let r = cluster_power_sim(1000, 7, &[0.0, 0.3], 300, 20, 0.3, 1.645);
    assert!(r.naive_false_block_rate_by_rho["0.3"] > 0.2);
    assert!(r.naive_false_block_rate_by_rho["0"] < 0.08);
    assert!(r.adjusted_false_block_rate_by_rho["0.3"] < 0.08);
}
