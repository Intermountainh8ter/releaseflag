//! Seeded simulation: a fixed-size paired canary gated by a one-sided exact
//! McNemar test. Compares a two-way Pass/Block gate with a three-way gate that
//! returns Hold when the canary is smaller than the 80%-power size for a stated
//! drop. Reports silent-miss rate (planted regression passed) and hold share.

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
pub struct Cell {
    pub n: u32,
    /// Two-way gate: planted regression passed.
    pub miss_rate: f64,
    /// Three-way gate: planted regression held (not blocked, n below required size).
    pub hold_share: f64,
    /// Three-way gate: planted regression still passed silently.
    pub three_way_miss_rate: f64,
    /// Share of two-way silent passes that the three-way gate turned into Hold.
    pub silent_pass_to_hold: f64,
    /// Planted regression blocked (power).
    pub block_rate: f64,
    /// Unchanged release blocked (either gate).
    pub false_block_rate: f64,
    /// Unchanged release held by the three-way gate.
    pub unchanged_hold_share: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct CanaryHoldReport {
    pub releases: u32,
    pub discordant_share: f64,
    pub true_drop: f64,
    pub alpha: f64,
    pub required_n: u32,
    pub grid: Vec<Cell>,
}

/// pmf of Binomial(m, p) for k = 0..=m.
fn binom_pmf(m: usize, p: f64) -> Vec<f64> {
    let mut v = vec![0.0; m + 1];
    v[0] = (1.0 - p).powi(m as i32);
    for k in 0..m {
        v[k + 1] = v[k] * (m - k) as f64 / (k + 1) as f64 * p / (1.0 - p);
    }
    v
}

/// Smallest b with P(Bin(m, 0.5) >= b) <= alpha, or m + 1 when none exists.
pub fn critical_b(m: usize, alpha: f64) -> usize {
    let pmf = binom_pmf(m, 0.5);
    let mut tail = 0.0;
    let mut crit = m + 1;
    for b in (0..=m).rev() {
        tail += pmf[b];
        if tail <= alpha {
            crit = b;
        } else {
            break;
        }
    }
    crit
}

/// Exact power of the one-sided McNemar gate at n pairs.
pub fn exact_power(n: usize, disc: f64, drop: f64, alpha: f64) -> f64 {
    let pb = 0.5 + drop / (2.0 * disc);
    let outer = binom_pmf(n, disc);
    let mut power = 0.0;
    for (m, w) in outer.iter().enumerate() {
        let crit = critical_b(m, alpha);
        if crit > m {
            continue;
        }
        let inner = binom_pmf(m, pb);
        power += w * inner[crit..].iter().sum::<f64>();
    }
    power
}

/// Smallest n whose exact power reaches `target`.
pub fn required_n(disc: f64, drop: f64, alpha: f64, target: f64) -> u32 {
    (10..4000u32)
        .find(|&n| exact_power(n as usize, disc, drop, alpha) >= target)
        .unwrap_or(4000)
}

fn draw(rng: &mut SplitMix, n: u32, disc: f64, pb: f64) -> (usize, usize) {
    let mut m = 0;
    let mut b = 0;
    for _ in 0..n {
        if rng.unit() < disc {
            m += 1;
            if rng.unit() < pb {
                b += 1;
            }
        }
    }
    (m, b)
}

pub fn canary_hold_sim(
    releases: u32,
    seed: u64,
    sizes: &[u32],
    disc: f64,
    drop: f64,
    alpha: f64,
) -> CanaryHoldReport {
    let req = required_n(disc, drop, alpha, 0.8);
    let pb_drop = 0.5 + drop / (2.0 * disc);
    let mut grid = Vec::new();
    for &n in sizes {
        let crit: Vec<usize> = (0..=n as usize).map(|m| critical_b(m, alpha)).collect();
        let mut rng = SplitMix(seed ^ (n as u64).rotate_left(23));
        let (mut pass_p, mut block_p) = (0u32, 0u32);
        let (mut block_u, mut pass_u) = (0u32, 0u32);
        for _ in 0..releases {
            let (m, b) = draw(&mut rng, n, disc, pb_drop);
            if b >= crit[m] {
                block_p += 1;
            } else {
                pass_p += 1;
            }
            let (m, b) = draw(&mut rng, n, disc, 0.5);
            if b >= crit[m] {
                block_u += 1;
            } else {
                pass_u += 1;
            }
        }
        let d = releases.max(1) as f64;
        let resolved = n >= req;
        let (hold_p, hold_u) = if resolved { (0, 0) } else { (pass_p, pass_u) };
        let _ = hold_u;
        let held_u = if resolved { 0 } else { pass_u };
        let _ = pass_u;
        grid.push(Cell {
            n,
            miss_rate: pass_p as f64 / d,
            hold_share: hold_p as f64 / d,
            three_way_miss_rate: (pass_p - hold_p) as f64 / d,
            silent_pass_to_hold: if pass_p == 0 { 0.0 } else { hold_p as f64 / pass_p as f64 },
            block_rate: block_p as f64 / d,
            false_block_rate: block_u as f64 / d,
            unchanged_hold_share: held_u as f64 / d,
        });
    }
    CanaryHoldReport {
        releases,
        discordant_share: disc,
        true_drop: drop,
        alpha,
        required_n: req,
        grid,
    }
}
