//! Seeded simulation: assignment correlation between two percentage-rollout
//! flags under three salt schemes (shared salt, per-flag salt with FNV-1a,
//! per-flag salt with a splitmix64-finalised hash). Reports the share of flag
//! pairs whose 2x2 chi-squared independence test rejects at 0.05.

use serde::Serialize;

struct SplitMix(u64);

fn mix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl SplitMix {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0.wrapping_sub(0x9E37_79B9_7F4A_7C15))
    }
}

pub const PERCENTAGES: [u32; 4] = [50, 25, 5, 1];
pub const USERS: u64 = 20000;
pub const CHI2_CRITICAL_1DF_05: f64 = 3.841;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scheme {
    PerFlagSplitmix,
    SharedSalt,
    PerFlagFnv,
}

impl Scheme {
    pub fn name(self) -> &'static str {
        match self {
            Scheme::PerFlagSplitmix => "per_flag_salt_splitmix64",
            Scheme::SharedSalt => "shared_salt",
            Scheme::PerFlagFnv => "per_flag_salt_fnv1a",
        }
    }
}

pub const SCHEMES: [Scheme; 3] = [Scheme::PerFlagSplitmix, Scheme::SharedSalt, Scheme::PerFlagFnv];

pub fn fnv1a(salt: u64, user: u64) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in salt.to_le_bytes().iter().chain(user.to_le_bytes().iter()) {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn bucket(scheme: Scheme, salt: u64, user: u64) -> u64 {
    match scheme {
        Scheme::PerFlagFnv => fnv1a(salt, user) % 100,
        _ => mix(mix(salt).wrapping_add(user)) % 100,
    }
}

/// Pearson chi-squared on the 2x2 table [[a,b],[c,d]]; None when a margin is empty.
pub fn chi2_2x2(a: u64, b: u64, c: u64, d: u64) -> Option<f64> {
    let (a, b, c, d) = (a as f64, b as f64, c as f64, d as f64);
    let n = a + b + c + d;
    let (r1, r2, c1, c2) = (a + b, c + d, a + c, b + d);
    if r1 == 0.0 || r2 == 0.0 || c1 == 0.0 || c2 == 0.0 {
        return None;
    }
    let det = a * d - b * c;
    Some(n * det * det / (r1 * r2 * c1 * c2))
}

#[derive(Debug, Serialize, PartialEq)]
pub struct CellReport {
    pub scheme: String,
    pub rollout_pct: u32,
    pub pairs: u32,
    pub rejections: u32,
    pub rejection_share: f64,
}

pub fn pair_rejects(scheme: Scheme, pct: u32, salt_a: u64, salt_b: u64) -> bool {
    let (mut a, mut b, mut c, mut d) = (0u64, 0u64, 0u64, 0u64);
    for u in 0..USERS {
        let x = bucket(scheme, salt_a, u) < pct as u64;
        let y = bucket(scheme, salt_b, u) < pct as u64;
        match (x, y) {
            (true, true) => a += 1,
            (true, false) => b += 1,
            (false, true) => c += 1,
            (false, false) => d += 1,
        }
    }
    chi2_2x2(a, b, c, d).is_some_and(|v| v > CHI2_CRITICAL_1DF_05)
}

pub fn salt_corr_sim(pairs: u32, seed: u64) -> Vec<CellReport> {
    let mut out = Vec::new();
    for (si, &scheme) in SCHEMES.iter().enumerate() {
        for &pct in PERCENTAGES.iter() {
            let mut rng = SplitMix(seed ^ ((si as u64) << 40) ^ ((pct as u64) << 20));
            let mut rej = 0u32;
            for _ in 0..pairs {
                let sa = rng.next_u64();
                let sb = if scheme == Scheme::SharedSalt { sa } else { rng.next_u64() };
                if pair_rejects(scheme, pct, sa, sb) {
                    rej += 1;
                }
            }
            out.push(CellReport {
                scheme: scheme.name().to_string(),
                rollout_pct: pct,
                pairs,
                rejections: rej,
                rejection_share: rej as f64 / pairs.max(1) as f64,
            });
        }
    }
    out
}
