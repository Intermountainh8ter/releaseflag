//! Seeded simulation: pairwise judge with a first-slot position bias and zero
//! true quality gap. Compares a one-order ship gate (candidate always first)
//! with a both-orders gate (candidate must clear the threshold in both orders).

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
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct OrderBiasReport {
    pub releases: u32,
    pub comparisons_per_order: u32,
    pub ship_threshold: f64,
    pub biases: Vec<f64>,
    pub false_ship_rate_one_order_by_bias: BTreeMap<String, f64>,
    pub false_ship_rate_both_orders_by_bias: BTreeMap<String, f64>,
}

pub fn bias_key(b: f64) -> String {
    format!("{b:.2}")
}

fn win_rate(rng: &mut SplitMix, n: u32, p: f64) -> f64 {
    let p = p.clamp(0.0, 1.0);
    (0..n).filter(|_| rng.unit() < p).count() as f64 / n.max(1) as f64
}

pub fn order_bias_sim(
    releases: u32,
    seed: u64,
    biases: &[f64],
    comparisons: u32,
    threshold: f64,
) -> OrderBiasReport {
    let mut one = BTreeMap::new();
    let mut both = BTreeMap::new();
    for &b in biases {
        let mut rng = SplitMix(seed ^ b.to_bits().rotate_left(17));
        let (mut s1, mut s2) = (0u32, 0u32);
        for _ in 0..releases {
            let first = win_rate(&mut rng, comparisons, 0.5 + b) >= threshold;
            let second = win_rate(&mut rng, comparisons, 0.5 - b) >= threshold;
            s1 += first as u32;
            s2 += (first && second) as u32;
        }
        let d = releases.max(1) as f64;
        one.insert(bias_key(b), s1 as f64 / d);
        both.insert(bias_key(b), s2 as f64 / d);
    }
    OrderBiasReport {
        releases,
        comparisons_per_order: comparisons,
        ship_threshold: threshold,
        biases: biases.to_vec(),
        false_ship_rate_one_order_by_bias: one,
        false_ship_rate_both_orders_by_bias: both,
    }
}
