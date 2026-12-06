use releaseflag::canaryhold::{canary_hold_sim, critical_b, exact_power, required_n};

#[test]
fn deterministic() {
    let a = canary_hold_sim(100, 7, &[50, 800], 0.2, 0.05, 0.05);
    let b = canary_hold_sim(100, 7, &[50, 800], 0.2, 0.05, 0.05);
    assert_eq!(a, b);
}

#[test]
fn critical_b_exact() {
    // P(Bin(10,.5) >= 9) = 11/1024 <= .05; P(>= 8) = 56/1024 > .05
    assert_eq!(critical_b(10, 0.05), 9);
    assert_eq!(critical_b(3, 0.05), 4);
}

#[test]
fn power_grows_and_required_n_reaches_target() {
    assert!(exact_power(800, 0.2, 0.05, 0.05) > exact_power(50, 0.2, 0.05, 0.05));
    let n = required_n(0.2, 0.05, 0.05, 0.8);
    assert!(exact_power(n as usize, 0.2, 0.05, 0.05) >= 0.8);
    assert!(exact_power(n as usize - 1, 0.2, 0.05, 0.05) < 0.8);
}

#[test]
fn hold_only_below_required_size() {
    let r = canary_hold_sim(300, 7, &[50, 800], 0.2, 0.05, 0.05);
    assert!(r.grid[0].hold_share > 0.0);
    assert_eq!(r.grid[1].hold_share, 0.0);
    assert!(r.grid[0].false_block_rate < 0.05);
}
