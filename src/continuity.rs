//! Seeded simulation: one-sided continuity-corrected normal verdict vs exact
//! binomial verdict on identical simulated paired comparisons.

use crate::exactnormal::{exact_regress, exact_tail};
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
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct ContinuityVsExactReport {
    pub runs: u32,
    pub n_min: u32,
    pub n_max: u32,
    pub p_baseline: f64,
    pub z_crit: f64,
    pub alpha: f64,
    pub n_continuity_regress: u32,
    pub n_exact_regress: u32,
    pub n_verdict_disagreements: u32,
    pub verdict_disagreement_rate: f64,
    pub analytic_cells_disagreeing: u32,
    pub analytic_disagreement_rate: f64,
    pub regress_rate_exact: f64,
}

/// Continuity-corrected z: (b - c - 1) / sqrt(b + c) above z_crit.
pub fn continuity_regress(b: u32, n: u32, z_crit: f64) -> bool {
    let c = n - b;
    (b as f64 - c as f64 - 1.0) / (n as f64).sqrt() > z_crit
}

fn pmf(n: u32, p: f64, k: u32) -> f64 {
    let mut c = 1.0f64;
    for i in 0..k {
        c = c * (n - i) as f64 / (i + 1) as f64;
    }
    c * p.powi(k as i32) * (1.0 - p).powi((n - k) as i32)
}

pub fn continuity_vs_exact(
    runs: u32,
    seed: u64,
    n_min: u32,
    n_max: u32,
    p_baseline: f64,
    z_crit: f64,
    alpha: f64,
) -> ContinuityVsExactReport {
    let mut rng = SplitMix(seed);
    let span = (n_max - n_min + 1) as u64;
    let (mut nc, mut ne, mut nd) = (0, 0, 0);
    for _ in 0..runs {
        let n = n_min + (rng.next_u64() % span) as u32;
        let b = (0..n).filter(|_| rng.unit() < p_baseline).count() as u32;
        let c = continuity_regress(b, n, z_crit);
        let e = exact_regress(b, n, alpha);
        nc += c as u32;
        ne += e as u32;
        nd += (c != e) as u32;
    }
    let (mut cells, mut analytic, mut exact_rate) = (0u32, 0.0, 0.0);
    for n in n_min..=n_max {
        for b in 0..=n {
            let w = pmf(n, p_baseline, b) / span as f64;
            if continuity_regress(b, n, z_crit) != exact_regress(b, n, alpha) {
                cells += 1;
                analytic += w;
            }
            if exact_regress(b, n, alpha) {
                exact_rate += w;
            }
        }
    }
    let _ = exact_tail;
    ContinuityVsExactReport {
        runs,
        n_min,
        n_max,
        p_baseline,
        z_crit,
        alpha,
        n_continuity_regress: nc,
        n_exact_regress: ne,
        n_verdict_disagreements: nd,
        verdict_disagreement_rate: nd as f64 / runs as f64,
        analytic_cells_disagreeing: cells,
        analytic_disagreement_rate: analytic,
        regress_rate_exact: exact_rate,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(
            continuity_vs_exact(200, 3, 6, 25, 0.7, 1.645, 0.05),
            continuity_vs_exact(200, 3, 6, 25, 0.7, 1.645, 0.05)
        );
    }

    #[test]
    fn known_cells() {
        // n=7, b=6: z=(6-1-1)/sqrt(7)=1.51 -> no; exact 0.0625 -> no.
        assert!(!continuity_regress(6, 7, 1.645) && !exact_regress(6, 7, 0.05));
        // n=10, b=9: z=(9-1-1)/sqrt(10)=2.21 -> yes; exact 11/1024 -> yes.
        assert!(continuity_regress(9, 10, 1.645) && exact_regress(9, 10, 0.05));
    }

    #[test]
    fn rate_matches_analytic_cells() {
        let r = continuity_vs_exact(5000, 11, 6, 25, 0.7, 1.645, 0.05);
        assert!((r.verdict_disagreement_rate - r.analytic_disagreement_rate).abs() < 0.02);
    }
}
