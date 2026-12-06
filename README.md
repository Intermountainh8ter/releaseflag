# releaseflag

**Release-time aggregator across the pre-registered bench suite.**
Reads committed verdict JSONs from any subset of the eleven upstream
crates and emits one `PASS | HOLD | BLOCK` decision. No metrics,
no model inference, no override of an upstream verdict — this is the
one layer above them that turns N verdicts into a ship-gate.

![status: initial scaffold](https://img.shields.io/badge/status-initial%20scaffold-lightgrey)
![language: Rust](https://img.shields.io/badge/language-Rust-blue)
![license: MIT](https://img.shields.io/badge/license-MIT-blue)

## Why

The ten pre-reg bench crates each decide one question: did the
calibration pass, did the chain of custody hold, did the model reproduce
the paper's attack-success rate. Each publishes its verdict. At release
time, a reviewer still has to open every verdict file and run the
logic in their head. releaseflag is that logic as a committed Rust
decision rule, so CI reads an exit code and the review opens one
report.

## What is in this scaffold

- `ReleaseConfig { gates: Vec<Gate> }` — one `Gate` per upstream
  verdict: `name`, `file`, `verdict_path` (a `/`-separated pointer),
  exhaustive `map` from verdict value to `Outcome`, informational
  `weight`.
- `aggregate(&config, &base_dir) -> Report` — reads each gate's file,
  extracts the verdict, maps to Outcome, folds into the final
  `Decision`.
- Decision rule (pre-reg §4): max over outcome by rank Block > Hold
  > Pass. Weights are informational.
- No silent defaults (pre-reg §5): unmapped value, missing verdict
  field, and empty `gates` list each error with the gate named.
- CLI: `releaseflag decide --config release.json` exits 0 / 1 / 2
  for Pass / Hold / Block, or 3 on configuration error.

## Example

```json
{
  "name": "v1.3-ship-check",
  "gates": [
    {
      "name": "attestchain",
      "file": "attestchain/results/call_01.json",
      "verdict_path": "verdict",
      "map": {
        "Attested": "Pass",
        "PendingCertChain": "Hold",
        "Broken": "Block"
      },
      "weight": 1.0
    },
    {
      "name": "harnesspin",
      "file": "harnesspin/results/mmlu.json",
      "verdict_path": "verdict",
      "map": {
        "Matched": "Pass",
        "DivergedPinned": "Block",
        "Unverified": "Hold"
      },
      "weight": 2.0
    }
  ]
}
```

A reviewer looking at the output sees exactly which gate decided and
why; CI reads the exit code.

## What this crate does NOT do

- Compute metrics. Each upstream crate owns its own numbers.
- Replace an upstream pre-reg. Each gate's mapping is a release-level
  classification, not a change to the upstream.
- Hide a BLOCK. Shipping despite a Block requires removing the gate
  from the config — a visible change in review.

## License

MIT.

## missing-sweep

`releaseflag missing-sweep --config <cfg> --out <json>` removes each
gate's verdict file in turn (and each pair) and records the decision
under three missing-gate policies: error, Hold, Block. On the committed
`examples/release-check` config (all-present decision Block), the share
of the 6 subsets whose decision changes is 0.5 under Hold, 0.0 under Block and
1.0 under error (`results/753-missing-sweep.json`,
`/missing_sweep/policies/*/decision_change_share`).

## window-sim (iter 758)

`releaseflag window-sim --runs 1000 --seed 7 --out results/758-window-sim.json`
simulates 3 healthy gates with a 0.05 spurious-Block reading probability.
Result (seed 7, simulated, not real release data): a single reading flipped
the aggregate to Block in 0.136 of runs (analytic 0.1426250000000001); a
3-of-5 majority window flipped in 0.005. Source:
`results/758-window-sim.json`.

## Miss simulation (iter 1222)

`releaseflag miss-sim` simulates 3-gate releases where one gate is truly
bad. On 1000 seeded runs the single-reading rule failed to reach Block in
a share of 0.277 (analytic 0.27075) and the 5-reading 3-of-5 window in
0.153, from `results/1222-miss-sim.json`. The window lowers misses less
than half-way relative to its effect on false blocks.

## Rule comparison (simulated)

`releaseflag rule-compare --runs 1000 --seed 7 --out results/1233-rule-compare.json`
simulates 3 gates (one truly regressed, detected with probability 0.7; two
healthy with a 0.05 spurious Block; paired-item counts drawn from
{5,10,20,40}, thin if under 10). The max-rank rule gives Block where an
evidence-first rule gives Hold in 419 of 1000 runs (rate 0.419; analytic
0.4216), from `results/1233-rule-compare.json#/rule_disagreement/rate`.
Simulated only; the shipped decision rule is unchanged.

## Boundary sweep (simulated)

`releaseflag boundary-sweep --runs 1000 --seed 7 --out results/1239-boundary-sweep.json`
reruns the comparison above with the thin boundary at under 10 and at under
11 paired items. The disagreement rate is 0.419 at under 10 and 0.623 at
under 11, a rise of 0.204 (analytic 0.4216 and 0.6381), from
`results/1239-boundary-sweep.json#/boundary_sweep`. Simulated only; the
shipped decision rule is unchanged.

## Discordant-pair sweep (simulation)

`releaseflag discordant-sweep` compares an evidence-first rule keyed on total
paired items (thin if under 10) with one keyed on discordant pairs (thin if
under 6) on seeded simulated releases. On seed 7 with 1000 runs the two rules
gave different decisions in 430 runs (rate 0.43; exact analytic value
0.404), per `results/1240-discordant-sweep.json`. The shipped rule is unchanged.

## Exact vs normal-approximation verdict (iter 1241)

`releaseflag exact-vs-normal --runs 1000 --seed 7 --out results/1241-exact-vs-normal.json`
simulates paired comparisons with 6 to 25 discordant pairs. In
`results/1241-exact-vs-normal.json`, the one-sided normal-approximation
and exact binomial verdicts differ in 103 of 1000 runs
(`/exact_vs_normal/verdict_disagreement_rate` 0.103; analytic 0.0974).
The shipped decision rule is unchanged.

## Mid-p vs exact binomial (simulated, iter 1242)

`releaseflag midp-vs-exact` compares a one-sided mid-p binomial verdict with
the exact one on simulated paired comparisons. On seed 7 with 1000 runs the
two verdicts differed in 0.095 of runs (95 runs; analytic value 0.08403915512022138),
all with mid-p flagging a regression that exact did not (n_exact_only 0).
The shipped decision rule is unchanged. Source: `results/1242-midp-vs-exact.json`.

## Continuity-corrected normal vs exact binomial (simulated, iter 1244)

`releaseflag continuity-vs-exact` compares a one-sided continuity-corrected
normal verdict (z=(b-c-1)/sqrt(b+c) above 1.645) with the exact binomial
verdict on 1000 seeded SIMULATED paired comparisons. Verdict disagreement
rate: 0.0 (0 of 1000 runs; both flagged 378). The exact verdict flags a
regression in 0.372 of the simulated runs analytically. The shipped decision
rule is unchanged. Source: `results/1244-continuity-vs-exact.json`.

## Merge simulation (iter 1251, SIMULATED)

`releaseflag merge-sim --runs 1000 --seed 7 --out results/1251-merge-sim.json`
compares an any-block merge with a strict-majority-block merge over N
independent upstream sources that each wrongly report Block with probability
0.10 on a healthy release. At N=8 the any-block false-block rate is 0.586
(analytic 0.5695) and the strict-majority rate is 0.001. Source:
`results/1251-merge-sim.json#/merge`. The shipped decision rule is unchanged.

## corr-gate-sim (iteration 1271)

Seeded simulation, 1000 runs, seed 7, marginal false-fail rate 0.1 per gate
held fixed by a shared-shock mixture. At 8 gates the any-block false-block
rate is 0.332 at rho=0.5 and 0.577 at rho=0 (independent), from
`results/1271-corr-gate-sim.json`. The shipped decision rule is unchanged.

Reproduce: `cargo run --release --locked -q -- corr-gate-sim --runs 1000 --seed 7 --out results/1271-corr-gate-sim.json`

## Peeking gate simulation (iter 1657)

`releaseflag peeking-gate-sim --releases 2000 --seed 7 --out results/1657-peeking-gate-sim.json`
simulates a one-sided z gate on a failure rate (baseline 0.1, 1000
observations per release, critical value 1.645) under a true null, checked at
k equally spaced looks. Pre-registered expectation: 5-look false-block rate
between 0.065 and 0.115. Measured
(`results/1657-peeking-gate-sim.json#/peeking/fixed_gate/false_block_rate_at_looks_5`):
0.151, so the pre-registered range is refuted (the inflation is larger than
predicted). Single look: 0.0545; 20 looks: 0.232. The Bonferroni-split arm
gives 0.0425 at 5 looks, within the predicted bound of 0.06. Simulation only;
the shipped decision rule is unchanged.

## TOST non-inferiority gate simulation (iteration 1700)

`releaseflag tost-gate-sim` simulates releases where the candidate is worse
than the baseline by exactly the margin 0.02, with run-to-run sd 0.03. At 5
runs per arm the naive "no significant Welch difference" rule falsely passed
0.85825 of releases and a TOST gate 0.0023; TOST power at zero true gap with 5
runs per arm was 0.0036. Source: `results/1700-tost-gate-sim.json`. Simulated
data only; the shipped decision rule is unchanged.

## rowflip-gate-sim

Seeded simulation of an aggregate-only pass^3 gate against one with a per-row
flip budget (60 tasks, 6 truly regressed, 8 trials per task). The aggregate-only
gate shipped 0.84015 of releases despite the regressions; the row-flip-budget
gate shipped 0.0001, with a mean of 12.10105 rows flagged per release, so the
budget is noise-dominated at this trial count. See
`results/1713-rowflip-gate-sim.json`.

## Clean-release arm of the row-flip gate (simulation)

In a seeded simulation with no regressed task (20000 releases, 60 tasks,
8 trials, k=3), the row-flip-budget gate blocked 0.99765 of releases and the
aggregate-only gate 0.0213, with 9.6357 rows flagged per release on average.
At 8 trials the row rule is noise-dominated. See
`results/1714-cleanrelease-gate-sim.json`; reproduce with
`cargo run --release --locked -q -- cleanrelease-gate-sim --releases 20000 --seed 7 --out results/1714-cleanrelease-gate-sim.json`.

## Noisy labels (noisy-gate-sim)

`releaseflag noisy-gate-sim --releases 2000 --seed 7 --out results/1727-noisy-gate-sim.json`
flips each trial label with probability e on an unchanged release. In that
simulation the e-process gate's false-block rate was 0.0165 at e=0, 0.058 at
e=0.01 and 0.8685 at e=0.05; the fixed z gate's was 0.05, 0.2225 and 0.9915.
Simulated labels only; see results/1727-noisy-gate-sim.json.

## Paired noise (paired-noise-sim)

`releaseflag paired-noise-sim --releases 2000 --seed 7 --out results/1732-paired-noise-sim.json`
applies the same label flip to a re-measured baseline arm and the candidate
arm of an unchanged release. In that simulation at e=0.05 the paired z gate's
false-block rate was 0.0565 and the fixed-baseline z gate's was 0.994; at e=0.1
they were 0.0625 and 1. Simulated labels only; see
results/1732-paired-noise-sim.json.

## Judge drift (judge-drift-sim)

`releaseflag judge-drift-sim --releases 2000 --seed 7 --out results/1736-judge-drift-sim.json`
simulates an unchanged release (true failure rate 0.1, 1000 trials per arm)
where each judging run adds a per-run offset drawn from N(0, sd) to the observed
failure rate. In that simulation at sd 0.01 the cross-day z gate (arms judged in
different runs) falsely blocked 0.13 of releases and the same-run gate 0.049; at
sd 0.02 they were 0.2335 and 0.048. See results/1736-judge-drift-sim.json.

## cluster-power-sim

`releaseflag cluster-power-sim --releases 2000 --seed 7 --out results/1745-cluster-power-sim.json`
simulates canary and baseline judge scores in sessions of 20 (300 requests per
arm). At intra-session correlation 0.3 an i.i.d.-variance z gate falsely blocked
0.2545 of zero-drop releases (0.0475 at 0); the design-effect-adjusted gate
0.0525. Simulation with a known rho; see `results/1745-cluster-power-sim.json`.

## Judge agreement vs false-pass rate (simulation)

`releaseflag judge-kappa-sim` sweeps a symmetric judge so Cohen's kappa against
the true verdict is 0.13, 0.3, 0.5 and 0.8, with a real regression (true failure
rate 0.06 to 0.10, 1000 requests per arm). A paired z gate on judge flags
false-passed the regression in 0.8465 of 2000 releases at kappa 0.13 and 0.138
at kappa 0.8; the same gate on true labels false-passed at most 0.047. Seeded
simulation, not a measurement of any real judge. See
`results/1780-judge-kappa-sim.json`.

`releaseflag ramp-gate-sim` runs a seeded 1%/5%/25%/100% staged canary with a
per-stage one-sided z gate (Bonferroni over four stages, z_critical 2.2414).
In the seed-7 run a +0.04 regression was caught before 25% exposure in 0.9955
of 2000 releases and a +0.02 regression in 0.7125, while a null release was
falsely blocked in 0.0605 of releases, above the pre-registered 0.05 bound
(the z approximation at the 1% stage, 200 requests, is the likely cause; not
tested here). See `results/1786-ramp-gate-sim.json`.

## salt-corr-sim (iteration 2024)

Seeded SIMULATION of assignment correlation between two percentage-rollout
flags (2000 pairs per cell, 20000 sequential user IDs, seed 7, chi-squared
critical value 3.841). Rejection share of independence at 50% rollout: 0.0515
for a per-flag salt with a splitmix64-finalised hash, 1.0 for a shared salt,
and 0.648 for a per-flag salt with FNV-1a; at 1% rollout FNV-1a is 0.146 and
splitmix64 is 0.0415. The pre-registered splitmix64 range of 0.03 to 0.07
held at all four percentages. See `results/2024-salt-corr-sim.json`.
Reproduce: `cargo run --locked -q --release -- salt-corr-sim --pairs 2000 --seed 7 --out results/2024-salt-corr-sim.json`.

## fixed-floor-sim (SIMULATED)

`releaseflag fixed-floor-sim --releases 2000 --seed 7 --out results/2073-fixed-floor-sim.json`
compares a fixed floor, a delta-over-baseline gate and a paired-rerun gate on a
planted 0.05 drop. At high noise the fixed floor passed the regression in 0.5375
of releases and the delta gate in 0.6685 (pre-registered under 0.40, so that
clause is refuted). Fixed-floor false-blocks on unchanged releases were 0.0365
at low noise and 0.102 at high noise. See `results/2073-fixed-floor-sim.json`.

## Canary minimum detectable drop (simulated)

`releaseflag canary-mde` scans planted old-pass/new-fail drops for a one-sided
exact McNemar canary (alpha 0.05, target power 0.8, seed 7, 2000 replicates). At
discordant share 0.20 the smallest detectable drop was 0.055 at n=500 and 0.12
at n=100; at discordant share 0.10 and n=500 it was 0.04. SIMULATED; see
`results/2117-canary-mde.json`.
