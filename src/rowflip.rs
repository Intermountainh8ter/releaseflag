//! Seeded simulation: a release gate on aggregate pass^k alone against one that
//! also blocks when too many individual rows show a large measured pass^k drop.

use serde::Serialize;

struct SplitMix(u64);

impl SplitMix {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }
}

/// Unbiased pass^k estimate from `c` successes in `n` trials: C(c,k)/C(n,k).
pub fn pass_hat_k(c: u32, n: u32, k: u32) -> f64 {
    if c < k {
        return 0.0;
    }
    let mut r = 1.0;
    for i in 0..k {
        r *= (c - i) as f64 / (n - i) as f64;
    }
    r
}

#[derive(Debug, Serialize)]
pub struct RowflipReport {
    pub releases: u32,
    pub tasks: u32,
    pub regressed_tasks: u32,
    pub trials: u32,
    pub k: u32,
    pub regress_drop: f64,
    pub other_gain: f64,
    pub row_drop_threshold: f64,
    pub row_budget: u32,
    pub ship_rate_aggregate_only: f64,
    pub ship_rate_row_budget: f64,
    pub mean_rows_flagged: f64,
}

#[allow(clippy::too_many_arguments)]
pub fn rowflip_gate_sim(
    releases: u32,
    seed: u64,
    tasks: u32,
    regressed: u32,
    trials: u32,
    k: u32,
    drop: f64,
    gain: f64,
    row_threshold: f64,
    row_budget: u32,
) -> RowflipReport {
    let mut rng = SplitMix(seed);
    let mut ship_agg = 0u32;
    let mut ship_row = 0u32;
    let mut flagged_total = 0u64;
    let draw = |rng: &mut SplitMix, p: f64| (0..trials).filter(|_| rng.unit() < p).count() as u32;
    for _ in 0..releases {
        let (mut sb, mut sc, mut flagged) = (0.0, 0.0, 0u32);
        for t in 0..tasks {
            let p = 0.5 + 0.5 * rng.unit();
            let q = if t < regressed {
                (p - drop).max(0.0)
            } else {
                (p + gain).min(1.0)
            };
            let b = pass_hat_k(draw(&mut rng, p), trials, k);
            let c = pass_hat_k(draw(&mut rng, q), trials, k);
            sb += b;
            sc += c;
            if b - c >= row_threshold {
                flagged += 1;
            }
        }
        flagged_total += flagged as u64;
        if sc >= sb {
            ship_agg += 1;
            if flagged <= row_budget {
                ship_row += 1;
            }
        }
    }
    let n = releases as f64;
    RowflipReport {
        releases,
        tasks,
        regressed_tasks: regressed,
        trials,
        k,
        regress_drop: drop,
        other_gain: gain,
        row_drop_threshold: row_threshold,
        row_budget,
        ship_rate_aggregate_only: ship_agg as f64 / n,
        ship_rate_row_budget: ship_row as f64 / n,
        mean_rows_flagged: flagged_total as f64 / n,
    }
}

#[derive(Debug, Serialize)]
pub struct CleanReleaseReport {
    pub block_rate_aggregate_only: f64,
    pub block_rate_row_budget: f64,
    pub mean_rows_flagged: f64,
}

/// Clean release: no regressed task, every task gains `gain`. Block = not shipped.
#[allow(clippy::too_many_arguments)]
pub fn cleanrelease_gate_sim(
    releases: u32,
    seed: u64,
    tasks: u32,
    trials: u32,
    k: u32,
    gain: f64,
    row_threshold: f64,
    row_budget: u32,
) -> CleanReleaseReport {
    let r = rowflip_gate_sim(releases, seed, tasks, 0, trials, k, 0.0, gain, row_threshold, row_budget);
    CleanReleaseReport {
        block_rate_aggregate_only: 1.0 - r.ship_rate_aggregate_only,
        block_rate_row_budget: 1.0 - r.ship_rate_row_budget,
        mean_rows_flagged: r.mean_rows_flagged,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_release_row_gate_blocks_at_least_as_much() {
        let r = cleanrelease_gate_sim(300, 3, 60, 8, 3, 0.05, 0.25, 2);
        assert!(r.block_rate_row_budget >= r.block_rate_aggregate_only);
        assert!((0.0..=1.0).contains(&r.block_rate_row_budget));
    }

    #[test]
    fn clean_release_deterministic() {
        let a = cleanrelease_gate_sim(200, 7, 60, 8, 3, 0.05, 0.25, 2);
        let b = cleanrelease_gate_sim(200, 7, 60, 8, 3, 0.05, 0.25, 2);
        assert_eq!(a.block_rate_row_budget, b.block_rate_row_budget);
    }

    #[test]
    fn pass_hat_k_values() {
        assert_eq!(pass_hat_k(8, 8, 3), 1.0);
        assert_eq!(pass_hat_k(2, 8, 3), 0.0);
        assert!((pass_hat_k(4, 8, 2) - (4.0 * 3.0) / (8.0 * 7.0)).abs() < 1e-12);
    }

    #[test]
    fn deterministic() {
        let a = rowflip_gate_sim(200, 7, 60, 6, 8, 3, 0.3, 0.05, 0.25, 2);
        let b = rowflip_gate_sim(200, 7, 60, 6, 8, 3, 0.3, 0.05, 0.25, 2);
        assert_eq!(a.ship_rate_aggregate_only, b.ship_rate_aggregate_only);
        assert_eq!(a.ship_rate_row_budget, b.ship_rate_row_budget);
    }

    #[test]
    fn row_gate_never_ships_more() {
        let r = rowflip_gate_sim(300, 3, 60, 6, 8, 3, 0.3, 0.05, 0.25, 2);
        assert!(r.ship_rate_row_budget <= r.ship_rate_aggregate_only);
    }

    #[test]
    fn no_regression_ships_often() {
        let r = rowflip_gate_sim(300, 3, 60, 0, 8, 3, 0.3, 0.05, 0.25, 2);
        assert!(r.ship_rate_aggregate_only > 0.9);
    }
}
