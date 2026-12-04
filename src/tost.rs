//! Seeded simulation: a naive "no significant difference" release rule against
//! a two one-sided Welch t-tests (TOST) non-inferiority gate at a fixed margin.

use serde::Serialize;
use std::collections::BTreeMap;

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
    fn normal(&mut self) -> f64 {
        let (u, v) = (self.unit(), self.unit());
        (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
    }
}

fn ln_gamma(x: f64) -> f64 {
    const C: [f64; 6] = [
        76.18009172947146,
        -86.50532032941677,
        24.01409824083091,
        -1.231739572450155,
        0.1208650973866179e-2,
        -0.5395239384953e-5,
    ];
    let mut y = x;
    let tmp = x + 5.5 - (x + 0.5) * (x + 5.5).ln();
    let mut ser = 1.000000000190015;
    for c in C {
        y += 1.0;
        ser += c / y;
    }
    -tmp + (2.5066282746310005 * ser / x).ln()
}

fn betacf(a: f64, b: f64, x: f64) -> f64 {
    let tiny = 1e-300;
    let (qab, qap, qam) = (a + b, a + 1.0, a - 1.0);
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < tiny {
        d = tiny;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..300 {
        let m = m as f64;
        let m2 = 2.0 * m;
        let aa = m * (b - m) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < tiny {
            d = tiny;
        }
        c = 1.0 + aa / c;
        if c.abs() < tiny {
            c = tiny;
        }
        d = 1.0 / d;
        h *= d * c;
        let aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < tiny {
            d = tiny;
        }
        c = 1.0 + aa / c;
        if c.abs() < tiny {
            c = tiny;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < 1e-14 {
            break;
        }
    }
    h
}

fn inc_beta(a: f64, b: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let bt = (ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * x.ln() + b * (1.0 - x).ln()).exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        bt * betacf(a, b, x) / a
    } else {
        1.0 - bt * betacf(b, a, 1.0 - x) / b
    }
}

/// Student-t CDF for real df > 0.
pub fn t_cdf(t: f64, df: f64) -> f64 {
    let x = df / (df + t * t);
    let tail = 0.5 * inc_beta(df / 2.0, 0.5, x);
    if t > 0.0 {
        1.0 - tail
    } else {
        tail
    }
}

/// Upper-tail critical value: P(T > c) = p.
pub fn t_crit(p: f64, df: f64) -> f64 {
    let (mut lo, mut hi) = (0.0_f64, 1000.0_f64);
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if 1.0 - t_cdf(mid, df) > p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

fn mean_var(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    let s = v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0);
    (m, s)
}

/// Returns (naive_pass, tost_pass) for one release. diff = candidate - baseline.
fn decide(base: &[f64], cand: &[f64], margin: f64, alpha: f64) -> (bool, bool) {
    let (mb, vb) = mean_var(base);
    let (mc, vc) = mean_var(cand);
    let (nb, nc) = (base.len() as f64, cand.len() as f64);
    let se2 = vb / nb + vc / nc;
    let se = se2.sqrt();
    let df = se2 * se2 / ((vb / nb).powi(2) / (nb - 1.0) + (vc / nc).powi(2) / (nc - 1.0));
    let d = mc - mb;
    let naive = (d / se).abs() <= t_crit(alpha / 2.0, df);
    let c = t_crit(alpha, df);
    let tost = (d + margin) / se > c && (margin - d) / se > c;
    (naive, tost)
}

#[derive(Debug, Serialize, PartialEq)]
pub struct TostReport {
    pub releases: u32,
    pub run_sd: f64,
    pub margin: f64,
    pub alpha: f64,
    pub run_counts: Vec<u32>,
    pub false_pass_rate_at_margin: BTreeMap<String, BTreeMap<String, f64>>,
    pub power_at_zero_gap: BTreeMap<String, BTreeMap<String, f64>>,
    pub pass_rate_at_zero_gap_naive_note: &'static str,
}

fn rates(
    rng: &mut SplitMix,
    releases: u32,
    n: usize,
    gap: f64,
    sd: f64,
    margin: f64,
    alpha: f64,
) -> (f64, f64) {
    let (mut np, mut tp) = (0u32, 0u32);
    for _ in 0..releases {
        let base: Vec<f64> = (0..n).map(|_| 0.8 + sd * rng.normal()).collect();
        let cand: Vec<f64> = (0..n).map(|_| 0.8 - gap + sd * rng.normal()).collect();
        let (a, b) = decide(&base, &cand, margin, alpha);
        np += a as u32;
        tp += b as u32;
    }
    (np as f64 / releases as f64, tp as f64 / releases as f64)
}

pub fn tost_gate_sim(
    releases: u32,
    seed: u64,
    counts: &[u32],
    sd: f64,
    margin: f64,
    alpha: f64,
) -> TostReport {
    let mut rng = SplitMix(seed);
    let mut fp: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
    let mut pw: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
    for &n in counts {
        let key = format!("runs_{n}");
        let (nv, tt) = rates(&mut rng, releases, n as usize, margin, sd, margin, alpha);
        fp.entry("naive".into())
            .or_default()
            .insert(key.clone(), nv);
        fp.entry("tost".into()).or_default().insert(key.clone(), tt);
        let (nv, tt) = rates(&mut rng, releases, n as usize, 0.0, sd, margin, alpha);
        pw.entry("naive".into())
            .or_default()
            .insert(key.clone(), nv);
        pw.entry("tost".into()).or_default().insert(key, tt);
    }
    TostReport {
        releases,
        run_sd: sd,
        margin,
        alpha,
        run_counts: counts.to_vec(),
        false_pass_rate_at_margin: fp,
        power_at_zero_gap: pw,
        pass_rate_at_zero_gap_naive_note: "naive entry is its pass rate at zero true gap",
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct DataMarginReport {
    pub releases: u32,
    pub run_sd: f64,
    pub intended_margin: f64,
    pub margin_sd_multiple: f64,
    pub alpha: f64,
    pub run_counts: Vec<u32>,
    pub false_equivalent_rate_data_margin: BTreeMap<String, f64>,
    pub false_equivalent_rate_fixed_margin: BTreeMap<String, f64>,
    pub mean_data_margin: BTreeMap<String, f64>,
}

/// TOST pass with the margin set to `k` times the pooled sample SD of the same data.
fn decide_data_margin(base: &[f64], cand: &[f64], k: f64, alpha: f64) -> (bool, f64) {
    let (_, vb) = mean_var(base);
    let (_, vc) = mean_var(cand);
    let margin = k * ((vb + vc) / 2.0).sqrt();
    let (_, pass) = decide(base, cand, margin, alpha);
    (pass, margin)
}

/// Candidate is worse than baseline by exactly `intended`; compare a fixed margin
/// (`intended`) with a margin of `k` times the observed pooled SD.
pub fn tost_data_margin_sim(
    releases: u32,
    seed: u64,
    counts: &[u32],
    sd: f64,
    intended: f64,
    k: f64,
    alpha: f64,
) -> DataMarginReport {
    let mut rng = SplitMix(seed);
    let (mut dm, mut fm, mut mm) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    for &n in counts {
        let key = format!("runs_{n}");
        let n = n as usize;
        let (mut dp, mut fp, mut msum) = (0u32, 0u32, 0.0);
        for _ in 0..releases {
            let base: Vec<f64> = (0..n).map(|_| 0.8 + sd * rng.normal()).collect();
            let cand: Vec<f64> = (0..n).map(|_| 0.8 - intended + sd * rng.normal()).collect();
            let (p, m) = decide_data_margin(&base, &cand, k, alpha);
            dp += p as u32;
            msum += m;
            fp += decide(&base, &cand, intended, alpha).1 as u32;
        }
        let r = releases as f64;
        dm.insert(key.clone(), dp as f64 / r);
        fm.insert(key.clone(), fp as f64 / r);
        mm.insert(key, msum / r);
    }
    DataMarginReport {
        releases,
        run_sd: sd,
        intended_margin: intended,
        margin_sd_multiple: k,
        alpha,
        run_counts: counts.to_vec(),
        false_equivalent_rate_data_margin: dm,
        false_equivalent_rate_fixed_margin: fm,
        mean_data_margin: mm,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t_quantiles_match_tables() {
        assert!((t_crit(0.025, 8.0) - 2.306).abs() < 1e-3);
        assert!((t_crit(0.05, 4.0) - 2.132).abs() < 1e-3);
        assert!((t_cdf(0.0, 5.0) - 0.5).abs() < 1e-12);
    }

    #[test]
    fn deterministic_and_tost_controls_size() {
        let a = tost_gate_sim(2000, 7, &[5], 0.03, 0.02, 0.05);
        let b = tost_gate_sim(2000, 7, &[5], 0.03, 0.02, 0.05);
        assert_eq!(a, b);
        assert!(a.false_pass_rate_at_margin["tost"]["runs_5"] < 0.08);
        assert!(a.false_pass_rate_at_margin["naive"]["runs_5"] > 0.4);
    }

    #[test]
    fn data_margin_deterministic_and_wider_than_fixed() {
        let a = tost_data_margin_sim(1000, 7, &[20], 0.03, 0.02, 1.0, 0.05);
        let b = tost_data_margin_sim(1000, 7, &[20], 0.03, 0.02, 1.0, 0.05);
        assert_eq!(a, b);
        assert!(a.mean_data_margin["runs_20"] > 0.02);
        assert!(
            a.false_equivalent_rate_data_margin["runs_20"]
                > a.false_equivalent_rate_fixed_margin["runs_20"]
        );
    }
}
