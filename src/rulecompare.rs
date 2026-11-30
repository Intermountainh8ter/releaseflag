//! Seeded simulation comparing the shipped max-rank rule with an
//! evidence-first rule (any gate under `thin_below` paired items gives Hold).

use crate::{Decision, Outcome};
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
pub struct RuleCompareReport {
    pub runs: u32,
    pub gates: u32,
    pub p_detect: f64,
    pub p_false_block: f64,
    pub thin_below: u32,
    pub counts: Vec<u32>,
    pub disagreements: u32,
    pub rate: f64,
    pub analytic: f64,
}

fn fold(outcomes: &[Outcome]) -> Decision {
    outcomes
        .iter()
        .copied()
        .max_by_key(|o| o.rank())
        .map(Decision::from)
        .unwrap_or(Decision::Pass)
}

fn evidence_first(outcomes: &[Outcome], thin: bool) -> Decision {
    if thin {
        Decision::Hold
    } else {
        fold(outcomes)
    }
}

pub fn rule_compare(
    runs: u32,
    seed: u64,
    gates: u32,
    p_detect: f64,
    p_false_block: f64,
    counts: &[u32],
    thin_below: u32,
) -> RuleCompareReport {
    let mut rng = SplitMix(seed);
    let mut dis = 0u32;
    for _ in 0..runs {
        let mut outs = Vec::new();
        let mut thin = false;
        for g in 0..gates {
            let n = counts[(rng.next_u64() % counts.len() as u64) as usize];
            thin |= n < thin_below;
            let p = if g == 0 { p_detect } else { p_false_block };
            outs.push(if rng.unit() < p {
                Outcome::Block
            } else {
                Outcome::Pass
            });
        }
        if fold(&outs) == Decision::Block && evidence_first(&outs, thin) == Decision::Hold {
            dis += 1;
        }
    }
    let p_thin = counts.iter().filter(|c| **c < thin_below).count() as f64 / counts.len() as f64;
    let p_block = 1.0 - (1.0 - p_detect) * (1.0 - p_false_block).powi(gates as i32 - 1);
    RuleCompareReport {
        runs,
        gates,
        p_detect,
        p_false_block,
        thin_below,
        counts: counts.to_vec(),
        disagreements: dis,
        rate: dis as f64 / runs.max(1) as f64,
        analytic: (1.0 - (1.0 - p_thin).powi(gates as i32)) * p_block,
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct BoundarySweepReport {
    pub runs: u32,
    pub thin_below_low: u32,
    pub thin_below_high: u32,
    pub rate_thin_below_10: f64,
    pub rate_thin_below_11: f64,
    pub analytic_thin_below_10: f64,
    pub analytic_thin_below_11: f64,
    pub rise: f64,
}

/// Run the rule comparison at `thin_below` and `thin_below + 1` on the same seed.
pub fn boundary_sweep(
    runs: u32,
    seed: u64,
    gates: u32,
    p_detect: f64,
    p_false_block: f64,
    counts: &[u32],
    thin_below: u32,
) -> BoundarySweepReport {
    let lo = rule_compare(
        runs,
        seed,
        gates,
        p_detect,
        p_false_block,
        counts,
        thin_below,
    );
    let hi = rule_compare(
        runs,
        seed,
        gates,
        p_detect,
        p_false_block,
        counts,
        thin_below + 1,
    );
    BoundarySweepReport {
        runs,
        thin_below_low: thin_below,
        thin_below_high: thin_below + 1,
        rate_thin_below_10: lo.rate,
        rate_thin_below_11: hi.rate,
        analytic_thin_below_10: lo.analytic,
        analytic_thin_below_11: hi.analytic,
        rise: hi.rate - lo.rate,
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct DiscordantSweepReport {
    pub runs: u32,
    pub p_discordant: f64,
    pub thin_items_below: u32,
    pub thin_discordant_below: u32,
    pub n_verdict_disagreements: u32,
    pub rate: f64,
    pub analytic: f64,
}

fn binom_tail_ge(n: u32, p: f64, k: u32) -> f64 {
    let mut pmf = (1.0 - p).powi(n as i32);
    let mut cdf = 0.0;
    for i in 0..k.min(n + 1) {
        cdf += pmf;
        pmf *= (n - i) as f64 / (i + 1) as f64 * p / (1.0 - p);
    }
    1.0 - cdf
}

/// Compare an evidence-first rule keyed on total paired items with one keyed on discordant pairs.
#[allow(clippy::too_many_arguments)]
pub fn discordant_sweep(
    runs: u32,
    seed: u64,
    gates: u32,
    p_detect: f64,
    p_false_block: f64,
    counts: &[u32],
    p_discordant: f64,
    thin_items_below: u32,
    thin_discordant_below: u32,
) -> DiscordantSweepReport {
    let mut rng = SplitMix(seed);
    let mut dis = 0u32;
    for _ in 0..runs {
        let mut outs = Vec::new();
        let (mut thin_a, mut thin_b) = (false, false);
        for g in 0..gates {
            let n = counts[(rng.next_u64() % counts.len() as u64) as usize];
            let d = (0..n).filter(|_| rng.unit() < p_discordant).count() as u32;
            thin_a |= n < thin_items_below;
            thin_b |= d < thin_discordant_below;
            let p = if g == 0 { p_detect } else { p_false_block };
            outs.push(if rng.unit() < p {
                Outcome::Block
            } else {
                Outcome::Pass
            });
        }
        if evidence_first(&outs, thin_a) != evidence_first(&outs, thin_b) {
            dis += 1;
        }
    }
    let m = counts.len() as f64;
    let ok_a = counts.iter().filter(|c| **c >= thin_items_below).count() as f64 / m;
    let tail = |n: u32| binom_tail_ge(n, p_discordant, thin_discordant_below);
    let ok_b = counts.iter().map(|c| tail(*c)).sum::<f64>() / m;
    let ok_ab = counts
        .iter()
        .map(|c| {
            if *c >= thin_items_below {
                tail(*c)
            } else {
                0.0
            }
        })
        .sum::<f64>()
        / m;
    let g = gates as i32;
    DiscordantSweepReport {
        runs,
        p_discordant,
        thin_items_below,
        thin_discordant_below,
        n_verdict_disagreements: dis,
        rate: dis as f64 / runs.max(1) as f64,
        analytic: ok_a.powi(g) + ok_b.powi(g) - 2.0 * ok_ab.powi(g),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: [u32; 4] = [5, 10, 20, 40];

    #[test]
    fn deterministic() {
        assert_eq!(
            rule_compare(200, 7, 3, 0.7, 0.05, &C, 10),
            rule_compare(200, 7, 3, 0.7, 0.05, &C, 10)
        );
    }

    #[test]
    fn no_thin_gates_never_disagree() {
        assert_eq!(
            rule_compare(200, 1, 3, 0.7, 0.05, &[20, 40], 10).disagreements,
            0
        );
    }

    #[test]
    fn all_thin_always_block_disagrees() {
        let r = rule_compare(100, 1, 3, 1.0, 0.0, &[5], 10);
        assert_eq!(r.disagreements, 100);
    }

    #[test]
    fn analytic_matches_spec() {
        let r = rule_compare(1, 1, 3, 0.7, 0.05, &C, 10);
        assert!((r.analytic - 0.4216).abs() < 1e-3);
    }

    #[test]
    fn sweep_matches_rule_compare_and_rises() {
        let b = boundary_sweep(200, 7, 3, 0.7, 0.05, &C, 10);
        assert_eq!(
            b.rate_thin_below_10,
            rule_compare(200, 7, 3, 0.7, 0.05, &C, 10).rate
        );
        assert!(b.rate_thin_below_11 >= b.rate_thin_below_10);
        assert!((b.analytic_thin_below_11 - 0.6381).abs() < 1e-3);
    }

    #[test]
    fn discordant_deterministic_and_analytic_sane() {
        let a = discordant_sweep(300, 7, 3, 0.7, 0.05, &C, 0.2, 10, 6);
        assert_eq!(a, discordant_sweep(300, 7, 3, 0.7, 0.05, &C, 0.2, 10, 6));
        assert!(a.analytic > 0.0 && a.analytic < 1.0);
    }

    #[test]
    fn discordant_all_pairs_discordant_agree_when_items_not_thin() {
        let r = discordant_sweep(100, 1, 3, 0.7, 0.05, &[40], 1.0, 10, 6);
        assert_eq!(r.n_verdict_disagreements, 0);
    }

    #[test]
    fn binom_tail_edges() {
        assert!((binom_tail_ge(10, 0.2, 0) - 1.0).abs() < 1e-12);
        assert!((binom_tail_ge(5, 0.2, 6)).abs() < 1e-12);
        assert!((binom_tail_ge(1, 0.5, 1) - 0.5).abs() < 1e-12);
    }
}
