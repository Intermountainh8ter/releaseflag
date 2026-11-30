//! Seeded simulation: one-sided mid-p binomial verdict vs exact binomial
//! verdict on identical simulated paired comparisons.

use crate::exactnormal::exact_tail;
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
pub struct MidpVsExactReport {
    pub runs: u32,
    pub n_min: u32,
    pub n_max: u32,
    pub p_baseline: f64,
    pub alpha: f64,
    pub n_midp_regress: u32,
    pub n_exact_regress: u32,
    pub n_verdict_disagreements: u32,
    pub n_exact_only: u32,
    pub verdict_disagreement_rate: f64,
    pub analytic_disagreement_rate: f64,
}

fn pmf_half(n: u32, k: u32) -> f64 {
    exact_tail(n, k) - if k < n { exact_tail(n, k + 1) } else { 0.0 }
}

/// Mid-p tail: P(X > b) + 0.5 P(X = b) for X ~ Binomial(n, 0.5).
pub fn midp_tail(n: u32, b: u32) -> f64 {
    exact_tail(n, b) - 0.5 * pmf_half(n, b)
}

pub fn midp_regress(b: u32, n: u32, alpha: f64) -> bool {
    midp_tail(n, b) <= alpha
}

pub fn exact_regress(b: u32, n: u32, alpha: f64) -> bool {
    exact_tail(n, b) <= alpha
}

fn pmf(n: u32, p: f64, k: u32) -> f64 {
    let mut c = 1.0f64;
    for i in 0..k {
        c = c * (n - i) as f64 / (i + 1) as f64;
    }
    c * p.powi(k as i32) * (1.0 - p).powi((n - k) as i32)
}

pub fn midp_vs_exact(
    runs: u32,
    seed: u64,
    n_min: u32,
    n_max: u32,
    p_baseline: f64,
    alpha: f64,
) -> MidpVsExactReport {
    let mut rng = SplitMix(seed);
    let span = (n_max - n_min + 1) as u64;
    let (mut nm, mut ne, mut nd, mut nx) = (0, 0, 0, 0);
    for _ in 0..runs {
        let n = n_min + (rng.next_u64() % span) as u32;
        let b = (0..n).filter(|_| rng.unit() < p_baseline).count() as u32;
        let m = midp_regress(b, n, alpha);
        let e = exact_regress(b, n, alpha);
        nm += m as u32;
        ne += e as u32;
        nd += (m != e) as u32;
        nx += (e && !m) as u32;
    }
    let mut analytic = 0.0;
    for n in n_min..=n_max {
        for b in 0..=n {
            if midp_regress(b, n, alpha) != exact_regress(b, n, alpha) {
                analytic += pmf(n, p_baseline, b) / span as f64;
            }
        }
    }
    MidpVsExactReport {
        runs,
        n_min,
        n_max,
        p_baseline,
        alpha,
        n_midp_regress: nm,
        n_exact_regress: ne,
        n_verdict_disagreements: nd,
        n_exact_only: nx,
        verdict_disagreement_rate: nd as f64 / runs as f64,
        analytic_disagreement_rate: analytic,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(
            midp_vs_exact(200, 3, 6, 25, 0.7, 0.05),
            midp_vs_exact(200, 3, 6, 25, 0.7, 0.05)
        );
    }

    #[test]
    fn midp_tail_known_values() {
        // n=2: P(X>=2)=0.25, P(X=2)=0.25 -> mid-p 0.125.
        assert!((midp_tail(2, 2) - 0.125).abs() < 1e-12);
        assert!((midp_tail(10, 0) - (1.0 - 0.5 / 1024.0)).abs() < 1e-12);
    }

    #[test]
    fn midp_never_less_liberal_than_exact() {
        for n in 1..=30 {
            for b in 0..=n {
                assert!(midp_tail(n, b) <= exact_tail(n, b) + 1e-15);
            }
        }
        let r = midp_vs_exact(5000, 11, 6, 25, 0.7, 0.05);
        assert_eq!(r.n_exact_only, 0);
    }

    #[test]
    fn known_disagreement() {
        // n=7, b=6: exact tail 8/128=0.0625 (no), mid-p 0.0625-0.5*7/128=0.0352 (yes).
        assert!(midp_regress(6, 7, 0.05) && !exact_regress(6, 7, 0.05));
    }

    #[test]
    fn analytic_close_to_empirical_at_large_runs() {
        let r = midp_vs_exact(20000, 5, 6, 25, 0.7, 0.05);
        assert!((r.verdict_disagreement_rate - r.analytic_disagreement_rate).abs() < 0.01);
    }
}
