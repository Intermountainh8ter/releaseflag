//! Seeded simulation: one-sided normal-approximation verdict vs exact
//! binomial verdict on identical simulated paired comparisons.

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
pub struct ExactVsNormalReport {
    pub runs: u32,
    pub n_min: u32,
    pub n_max: u32,
    pub p_baseline: f64,
    pub z_crit: f64,
    pub alpha: f64,
    pub n_normal_regress: u32,
    pub n_exact_regress: u32,
    pub n_verdict_disagreements: u32,
    pub verdict_disagreement_rate: f64,
    pub analytic_disagreement_rate: f64,
}

fn binom_pmf(n: u32, p: f64, k: u32) -> f64 {
    let mut c = 1.0f64;
    for i in 0..k {
        c = c * (n - i) as f64 / (i + 1) as f64;
    }
    c * p.powi(k as i32) * (1.0 - p).powi((n - k) as i32)
}

/// P(X >= b) for X ~ Binomial(n, 0.5).
pub fn exact_tail(n: u32, b: u32) -> f64 {
    (b..=n).map(|k| binom_pmf(n, 0.5, k)).sum()
}

pub fn normal_regress(b: u32, n: u32, z_crit: f64) -> bool {
    let c = n - b;
    (b as f64 - c as f64) / (n as f64).sqrt() > z_crit
}

pub fn exact_regress(b: u32, n: u32, alpha: f64) -> bool {
    exact_tail(n, b) <= alpha
}

pub fn exact_vs_normal(
    runs: u32,
    seed: u64,
    n_min: u32,
    n_max: u32,
    p_baseline: f64,
    z_crit: f64,
    alpha: f64,
) -> ExactVsNormalReport {
    let mut rng = SplitMix(seed);
    let span = (n_max - n_min + 1) as u64;
    let (mut nn, mut ne, mut nd) = (0, 0, 0);
    for _ in 0..runs {
        let n = n_min + (rng.next_u64() % span) as u32;
        let b = (0..n).filter(|_| rng.unit() < p_baseline).count() as u32;
        let a = normal_regress(b, n, z_crit);
        let e = exact_regress(b, n, alpha);
        nn += a as u32;
        ne += e as u32;
        nd += (a != e) as u32;
    }
    let mut analytic = 0.0;
    for n in n_min..=n_max {
        for b in 0..=n {
            if normal_regress(b, n, z_crit) != exact_regress(b, n, alpha) {
                analytic += binom_pmf(n, p_baseline, b) / span as f64;
            }
        }
    }
    ExactVsNormalReport {
        runs,
        n_min,
        n_max,
        p_baseline,
        z_crit,
        alpha,
        n_normal_regress: nn,
        n_exact_regress: ne,
        n_verdict_disagreements: nd,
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
            exact_vs_normal(200, 3, 6, 25, 0.7, 1.645, 0.05),
            exact_vs_normal(200, 3, 6, 25, 0.7, 1.645, 0.05)
        );
    }

    #[test]
    fn tail_edges() {
        assert!((exact_tail(10, 0) - 1.0).abs() < 1e-12);
        assert!((exact_tail(10, 10) - 1.0 / 1024.0).abs() < 1e-12);
    }

    #[test]
    fn all_baseline_agrees_and_none_agrees() {
        assert!(normal_regress(20, 20, 1.645) && exact_regress(20, 20, 0.05));
        assert!(!normal_regress(5, 10, 1.645) && !exact_regress(5, 10, 0.05));
    }

    #[test]
    fn known_disagreement_at_small_n() {
        // n=6, b=5: z=1.633 (normal no), tail=7/64=0.109 (exact no); n=7,b=6: z=1.89 yes, tail=8/128=0.0625 no.
        assert!(normal_regress(6, 7, 1.645) && !exact_regress(6, 7, 0.05));
    }

    #[test]
    fn analytic_close_to_empirical_at_large_runs() {
        let r = exact_vs_normal(20000, 5, 6, 25, 0.7, 1.645, 0.05);
        assert!((r.verdict_disagreement_rate - r.analytic_disagreement_rate).abs() < 0.01);
    }
}
