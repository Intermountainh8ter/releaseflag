# Pre-registration additions

## 2026-11-28T00:28:19Z missing-sweep proposal:2536d04674b939441aaf58cb594f40dd24b0dbd1936ae53117888986b92ccdca

Hypothesis: on the committed examples/release-check config (all-present
decision Block, decided by the harnesspin gate), treating a missing verdict
file as Hold changes the final decision in a strictly positive share of the
single- and pair-removal subsets (those that remove the Block-deciding
gate), whereas treating it as Block changes none. The missing-gate policy
alone, not upstream evidence, decides the outcome in those subsets.

Metric: /missing_sweep/policies/hold/decision_change_share.
Expected: 0.5 (3 of 6 subsets), range 0.4 to 0.6.
Falsifier: the Hold share equals 0, or the Block share is above 0.
The error policy counts every subset as changed (the aggregate exits 3).

## 2026-11-28T00:47:25Z window-sim proposal:69f0ead2e8c740ebf04aeae509b4ee95755937a2cb1ca63c54da3f5dd3f853bd

Hypothesis: on 1000 seeded SIMULATED release runs of a 3-gate config where
every gate is truly healthy and each reading is independently a spurious
Block with probability 0.05, a single-reading aggregate (max-rank rule)
flips to Block in a share of runs near 1-(0.95)^3 = 0.1426, while a
5-reading per-gate majority window (3 of 5 bad readings count a gate as
Block) flips in under one tenth of that share. The decision rule is
unchanged; only the reading policy differs.

Metric: /window/flip_rate_k1.
Expected: near 0.1426, range 0.11 to 0.18; flip_rate_k5 below one tenth of
flip_rate_k1.
Falsifier: flip_rate_k1 outside 0.11 to 0.18, or flip_rate_k5 at least one
tenth of flip_rate_k1.

## 2026-11-30T18:27:10Z miss-sim proposal:eb3f8fda3aeab80a1fbcbe4150ce6334b4a7b59539c7f117865b6c100f6dbcc2

Hypothesis: on 1000 seeded SIMULATED releases of a 3-gate config where one
gate is truly bad and each reading detects it with probability 0.7, while
the two healthy gates each give a spurious Block with probability 0.05 per
reading, the single-reading rule fails to reach Block in a share near
0.3*0.95^2 = 0.2708, and the 5-reading 3-of-5 window lowers that share but
to more than half of the single-reading share. The window fixes false
blocks much more than it fixes misses. The decision rule is unchanged.

Metric: /miss/false_pass_rate_k1.
Expected: near 0.2708, range 0.22 to 0.32; false_pass_rate_k5 near 0.163,
below k1 and above 0.5 times k1.
Falsifier: false_pass_rate_k1 outside 0.22 to 0.32, or false_pass_rate_k5
at or below half of false_pass_rate_k1, or not below false_pass_rate_k1.

## 2026-11-30T19:17:16Z rule-compare proposal:8913f2a97e8587466d883c02c18721ceb184373e4e3121278cfd57d85116c2cc

Hypothesis: on 1000 seeded SIMULATED releases of a 3-gate config where gate 0
has a true regression detected with probability 0.7 per run, the two healthy
gates give a spurious Block with probability 0.05, and each gate's
paired-item count is drawn uniformly from {5,10,20,40} (thin if under 10),
the max-rank rule and an evidence-first rule (any thin gate gives Hold,
otherwise max-rank) disagree (max-rank gives Block, evidence-first gives
Hold) in a share of runs near (1-0.75^3)*(1-0.3*0.95^2) = 0.4216. The
shipped decision rule is unchanged.

Metric: /rule_disagreement/rate.
Expected: near 0.4216, range 0.37 to 0.47.
Falsifier: rate outside 0.37 to 0.47 on seed 7 with 1000 runs.

## 2026-11-30T19:46:32Z boundary-sweep proposal:1b8d4127b600d213a5d06008ecc0ec7e063ddced4f2af95417ec1c39272c0730

Hypothesis: on 1000 seeded SIMULATED releases (3 gates, gate 0 truly
regressed with detection probability 0.7, two healthy gates with spurious
Block probability 0.05, paired-item counts uniform on {5,10,20,40}), moving
the thin boundary from "under 10" to "under 11" makes the 10-pair gates thin
and raises the max-rank vs evidence-first disagreement rate from near 0.4216
to near 0.875*0.72925 = 0.6381, a rise of at least 0.15 absolute. The
shipped decision rule is unchanged.

Metric: /boundary_sweep/rate_thin_below_11.
Expected: near 0.638, range 0.58 to 0.70, and at least 0.15 above
rate_thin_below_10.
Falsifier: rate_thin_below_11 outside 0.58 to 0.70, or less than 0.15 above
rate_thin_below_10, on seed 7 with 1000 runs.

## 2026-11-30T19:50:16Z discordant-sweep proposal:1ee2fa9a9a0096fff446effa7f15dcaec1fde2b1047eaec64f6b91ca10cb3fc0

Hypothesis: on 1000 seeded SIMULATED releases (3 gates, gate 0 truly
regressed with detection probability 0.7, two healthy gates with spurious
Block probability 0.05, paired-item count per gate uniform on {5,10,20,40},
each pair discordant with probability 0.2), the total-items evidence-first
rule (any gate under 10 items gives Hold) and the discordant-pair
evidence-first rule (any gate under 6 discordant pairs gives Hold) give
different decisions in a share of runs near 0.404. The shipped decision rule
is unchanged. The report also carries an exact binomial analytic value.

Metric: /discordant_sweep/n_verdict_disagreements.
Expected: near 404 of 1000 runs, range 360 to 450.
Falsifier: n_verdict_disagreements outside 360 to 450 on seed 7 with 1000
runs.

## 2026-11-30T19:54:32Z exact-vs-normal proposal:d591b1b671cdba36eea393e84f146e110d889f391fa92fb26ab572b5d3d94257

Hypothesis: on 1000 seeded SIMULATED paired comparisons (discordant count
uniform on 6..25, each discordant pair favouring the baseline with
probability 0.7), a one-sided normal-approximation verdict
(z=(b-c)/sqrt(b+c) above 1.645) and a one-sided exact binomial verdict
(tail probability at most 0.05) differ in a share of runs near the analytic
value 0.0974. The shipped decision rule is unchanged.

Metric: /exact_vs_normal/verdict_disagreement_rate.
Expected: near 0.097, range 0.07 to 0.13.
Falsifier: verdict_disagreement_rate outside 0.07 to 0.13 on seed 7 with
1000 runs.

## 2026-11-30T19:58:32Z midp-vs-exact proposal:d6faee270cc7e6cdc0541fc8ab668dcb86d527a650ed5dc0789f096fb52c569d

Hypothesis: on 1000 seeded SIMULATED paired comparisons (discordant count
uniform on 6..25, each discordant pair favouring the baseline with
probability 0.7), a one-sided mid-p binomial verdict (mid-p tail at most
0.05) and a one-sided exact binomial verdict (tail at most 0.05) differ in a
share of runs near the analytic value 0.0840, always with mid-p flagging a
regression that exact does not. The shipped decision rule is unchanged.

Metric: /midp_vs_exact/verdict_disagreement_rate.
Expected: near 0.084, range 0.06 to 0.11.
Falsifier: verdict_disagreement_rate outside 0.06 to 0.11 on seed 7 with
1000 runs, or any run where exact flags and mid-p does not.

## 2026-11-30T20:08:57Z continuity-vs-exact proposal:4186fccb725c32caca2256efe411e59bebee95ddf24d6ea03cfaced0de5e8c9f

Hypothesis: on 1000 seeded SIMULATED paired comparisons (discordant count
uniform on 6..25, each discordant pair favouring the baseline with
probability 0.7), a one-sided continuity-corrected normal verdict
(z=(b-c-1)/sqrt(b+c) above 1.645) and a one-sided exact binomial verdict
(tail at most 0.05) never differ. The shipped decision rule is unchanged.

Metric: /continuity_vs_exact/verdict_disagreement_rate.
Expected: equals 0.0.
Falsifier: any run where the verdicts differ (rate above 0.0) on seed 7 with
1000 runs.

## 2026-11-30T21:26:13Z merge-sim proposal:76c00d5a5105218e15c5ad455c8d73e69986f4da0aca4e5c876b2ed2dda3b942

Hypothesis: on 1000 seeded SIMULATED healthy releases per source count, where
each of N independent upstream sources wrongly reports Block with probability
0.10, an any-block merge false-blocks near the analytic 1-0.9^N, which is
0.5695 at N=8, while a strict-majority-block merge false-blocks at under 0.01
at N=8. The shipped decision rule is unchanged.

Metric: /merge/any_block/false_block_rate_at_n_sources_8.
Expected: near 0.5695, range 0.52 to 0.62.
Falsifier: any_block false_block_rate at N=8 outside 0.52 to 0.62 on seed 7
with 1000 runs, or majority false_block_rate at N=8 of 0.01 or more.

## 2026-11-30T23:21:00Z corr-gate-sim proposal:9244d145990d7185011819a91907585c29400d10a1c68bb999cb0a465f1e3f40

Hypothesis: on 1000 seeded SIMULATED healthy releases, with each gate's
marginal false-fail rate held at 0.10 via a shared-shock mixture (with
probability rho all gates share one Bernoulli(0.10) draw, else independent),
an any-block rule over 8 gates at rho=0.5 false-blocks near
rho*p+(1-rho)*(1-0.9^8) = 0.3348, below the independent value 0.5695 shipped
in 1251. The shipped decision rule is unchanged.

Metric: /corr/any_block/false_block_rate_at_n_gates_8_rho_0_5.
Expected: between 0.30 and 0.37, and below the rho=0 rate in the same run.
Falsifier: a rate at 8 gates and rho=0.5 outside 0.30 to 0.37, or not below the
rho=0 rate in the same run.

## 2026-11-30T23:43:45Z defect-gate-sim proposal:334de5cdf7b771fc7263fe32fc635f804a107d7669f1f78f81f82b5904ed6e97

Hypothesis: on 1000 seeded SIMULATED healthy releases, where each of k=8
tests is independently defective with probability 0.2 (a defective test always
fails) and otherwise flakes with probability 0.05, an any-fail gate
false-blocks near the analytic 1-(1-0.24)^8, and a strict-majority-fail gate
false-blocks at a clearly lower rate in the same run. The shipped decision
rule is unchanged.

Metric: /defective/any_fail/false_block_rate_at_k_8_defect_0_2.
Expected: near the analytic value, range 0.86 to 0.92, and above the
majority-gate rate in the same run.
Falsifier: any-fail false-block rate at k=8 and defect fraction 0.2 outside
0.86 to 0.92 on seed 7 with 1000 runs, or not above the majority-gate rate in
the same run.

## 2026-11-30T23:51:49Z retry-gate-sim proposal:6e9e698fc633cb31e116ded190e3b1b6e4dae3c53eaa6d7f3cfc4c212425eb0c

Hypothesis: on 1000 seeded SIMULATED tests that fail each run with marginal
probability 0.3, a retry-until-pass rule over k=4 reruns, where with
probability rho all reruns share one Bernoulli(0.3) draw and otherwise are
independent, passes (false pass) at about 1-(rho*q+(1-rho)*q^k) at rho=0.5,
lower than the independent-runs value at rho=0 in the same run by at least
0.10. The shipped decision rule is unchanged.

Metric: /retry/any_pass/false_pass_rate_at_k_4_rho_0_5.
Expected: between 0.826 and 0.866, and at least 0.10 below the rho=0 rate.
Falsifier: a rate at k=4 and rho=0.5 outside 0.826 to 0.866, or a gap to the
rho=0 rate smaller than 0.10.

## 2026-11-30T23:59:02Z oblivious-gate-sim proposal:1774e11f6c7e01c52ade3a07bb45195eb429cc4fd777144c2068e6bf8e0c0634

Hypothesis: on 2000 seeded SIMULATED releases, half truly bad and half
healthy, an any-block aggregate over 8 gates that each ignore the release and
emit Block with probability 0.1 catches bad releases and false-blocks healthy
ones at the same rate near 1-0.9^8, so its Youden J (catch rate minus
false-block rate) is within 0.06 of zero. The shipped decision rule is
unchanged.

Metric: /oblivious/any_block/youden_j_at_n_gates_8.
Expected: near 0, range -0.06 to 0.06.
Falsifier: a Youden J at 8 oblivious gates outside -0.06 to 0.06 on seed 7
with 2000 releases, or a catch rate more than 0.06 away from the false-block
rate in the same run.

## 2026-12-04T10:22:40Z peeking-gate-sim proposal:e477fb17aeaf50843d3da5209d7d82873ae960a04b2850c066db9ac9a1354528

Hypothesis: on 2000 seeded SIMULATED releases whose true failure rate equals
the baseline 0.1 (so every block is a false block), with 1000 observations per
release and a one-sided normal-approximation z gate at critical value 1.645,
blocking if any of 5 equally spaced looks rejects inflates the false-block
rate to between 0.065 and 0.115, at least 0.02 above the single-look rate in
the same run; splitting alpha as 0.05/5 per look brings the 5-look rate back
to at most 0.06. The shipped decision rule is unchanged.

Metric: /peeking/fixed_gate/false_block_rate_at_looks_5.
Expected: increases to between 0.065 and 0.115, at least 0.02 above the
1-look rate.
Falsifier: a 5-look false-block rate outside 0.065 to 0.115 on seed 7 with
2000 releases, a gap to the 1-look rate smaller than 0.02, or a
Bonferroni-split 5-look rate above 0.06.

Result (peeking-gate-sim): 5-look false-block rate 0.151, outside the
pre-registered 0.065 to 0.115, so the range hypothesis is refuted; the gap to
the 1-look rate (0.0545) and the Bonferroni 5-look rate (0.0425) were as
predicted. See results/1657-peeking-gate-sim.json.

## 2026-12-04T10:34:16Z eprocess-gate-sim proposal:a41f05effaa29235ed3f645dd3a217c31362d8f2a264789045d1a285808e54c2

Hypothesis: on 2000 seeded SIMULATED releases with true failure rate equal to
the baseline 0.1, 1000 observations per release and alpha 0.05, a Bernoulli
likelihood-ratio e-process (alternative rate 0.15, block when e >= 20 at any
look) keeps the false-block rate at or below 0.05 at every look count in
1, 2, 5, 10, 20 (Ville's inequality), while at a true failure rate of 0.13 its
5-look detection rate is lower than the fixed-horizon 5-look z gate's
detection rate in the same run. The shipped decision rule is unchanged.

Metric: /eprocess/false_block_rate_at_looks_5.
Expected: decreases to at most 0.05 (range 0 to 0.05), well below the
fixed-horizon 0.151 from iteration 1657.
Falsifier: an e-process 5-look false-block rate above 0.065 on seed 7 with
2000 releases, or any look count above 0.065, or an e-process detection rate
at true rate 0.13 that is not lower than the fixed-gate 5-look detection
rate.

Result (eprocess-gate-sim): the e-process 5-look false-block rate was 0.0125,
and every look count was at most 0.0265, so the false-block hypothesis held.
At true rate 0.13 the e-process 5-look detection rate was 0.603 against 0.9465
for the fixed z gate, so the detection-cost hypothesis also held. See
results/1659-eprocess-gate-sim.json.

## 2026-12-04T13:26:37Z tost-gate-sim proposal:87fbd46e4b9d8382aed749a0c19758499beeff6cf94a3fa8cd1088f1ad7e0420

Hypothesis: in a seeded SIMULATION (20000 releases per run count, seed 7) where
each arm's per-run score is Gaussian with run-to-run sd 0.03 and the
candidate's true score is worse than the baseline by exactly the margin 0.02,
a TOST non-inferiority gate (one-sided Welch t tests, alpha 0.05, margin 0.02)
with 5 runs per arm falsely passes the candidate in at most 6% of releases,
while the naive rule (pass when a two-sided Welch t-test at alpha 0.05 is
non-significant) falsely passes in at least 50% at 5 runs per arm; and TOST
power at a true gap of zero with 5 runs per arm is below 50%. Run counts
3, 5, 10, 20. Student-t quantiles come from an in-crate incomplete-beta
implementation (no new dependency). The shipped decision rule is unchanged.

Metric: /false_pass_rate_at_margin/tost/runs_5.
Expected: at most 0.06 (range 0 to 0.06); naive rate at least 0.50.
Falsifier: a TOST false-pass rate above 0.065 at 5 runs per arm on seed 7 with
20000 releases, a naive false-pass rate below 0.50 at 5 runs per arm, or TOST
power at zero true gap with 5 runs per arm of 0.50 or more.

Result (tost-gate-sim): at 5 runs per arm the TOST false-pass rate was 0.0023
and the naive rule's was 0.85825, so the false-pass hypothesis held. TOST
power at zero true gap with 5 runs per arm was 0.0036, below 0.50, so the
power hypothesis held (the gate is very conservative at small run counts). See
results/1700-tost-gate-sim.json.

## 2026-12-04T13:48:51Z tost-data-margin-sim proposal:5942317b7271f7b70eb2eaf9d2447b9ee2d052e73af22b1ab9d5ce8d73bc9895

Hypothesis: in a seeded SIMULATION (20000 releases per run count, seed 7) with
Gaussian per-run scores (run sd 0.03) and candidate true score worse than
baseline by exactly the intended margin 0.02, a Welch TOST gate (alpha 0.05)
whose margin is 1.0 times the pooled sample SD falsely passes the candidate in
at least 15% of releases at 20 runs per arm, which is more than the
fixed-margin TOST false-pass rate at the same setting (0.04285 in
results/1700-tost-gate-sim.json). The shipped decision rule is unchanged.

Metric: /false_equivalent_rate_data_margin/runs_20.
Expected: increases to at least 0.15 (range 0.15 to 0.5).
Falsifier: a data-margin false-equivalent rate below 0.15 at 20 runs per arm on
seed 7 with 20000 releases, or one not above the fixed-margin rate at the same
run count in the same results file.

Result (tost-data-margin-sim): at 20 runs per arm the data-margin
false-equivalent rate was 0.26535 against 0.0459 for the fixed margin, so the
hypothesis held. At 3 and 5 runs per arm the data-margin rate was 0.0. See
results/1705-tost-data-margin-sim.json.

## 2026-12-04T15:39:53Z rowflip-gate-sim proposal:0b61439c8b6c2b0a12b28028102b70fdecc4c2e4d85977dc9b78df413f746d11

Hypothesis: in a seeded SIMULATION (20000 releases, seed 7) of 60 tasks with
per-task success probabilities drawn from Uniform(0.5,1.0), where 6 tasks drop
by 0.3 in the candidate while the other 54 gain 0.05 (clamped to 1.0), and 8
measured trials per task per arm, a gate that ships when the candidate's
aggregate pass^3 estimate is at least the baseline's ships at least 50% of
releases despite the true row regressions, and a gate that also blocks when more
than 2 rows show a measured pass^3 drop of 0.25 or more ships strictly fewer of
them. The shipped decision rule is unchanged.

Metric: /gate/ship_rate_with_row_regression/aggregate_only.
Expected: increases to at least 0.50 (range 0.5 to 1.0); the row-flip-budget
rate is lower than the aggregate-only rate in the same file.
Falsifier: an aggregate-only ship rate below 0.50 at seed 7 with 20000
releases, or a row-flip-budget ship rate not strictly below the aggregate-only
rate in the same results file.

Result (rowflip-gate-sim): the aggregate-only ship rate was 0.84015 and the
row-flip-budget ship rate was 0.0001, so the hypothesis held. The mean number
of rows flagged per release was 12.10105, so at 8 trials per task the row rule
is dominated by measurement noise on unchanged rows and blocks almost every
release. See results/1713-rowflip-gate-sim.json.

## 2026-12-04T15:48:28Z cleanrelease-gate-sim proposal:77ed7ac82017319b2f5bc07fca1e34b6976055be3f895f0361bab6151815b17b

Hypothesis: in a seeded SIMULATION (20000 releases, seed 7) of the 1713
configuration (60 tasks, 8 trials per task per arm, k=3, row drop threshold
0.25, row budget 2) with zero regressed tasks (every task gains 0.05, clamped
to 1.0), the row-flip gate blocks at least half of these clean releases because
sampling noise alone flags more than 2 rows, while the aggregate-only gate
blocks few. The shipped decision rule is unchanged.

Metric: /arms/clean_release/block_rate (with sub-keys aggregate_only and
row_flip_budget; the pre-registered pointer /arms/clean_release/block_rate is
the row-flip-gate value, so block_rate is an object holding both).
Expected: row-flip block rate at least 0.50 (range 0.5 to 1.0), well above the
aggregate-only rate.
Falsifier: a row-flip-gate block rate on clean releases below 0.10.

Result (cleanrelease-gate-sim): on clean releases the row-flip-budget gate
blocked 0.99765 and the aggregate-only gate blocked 0.0213, so the hypothesis
held. The mean number of rows flagged per release was 9.6357 with no regressed
task. See results/1714-cleanrelease-gate-sim.json.

## 2026-12-04T16:56:28Z noisy-gate-sim proposal:94ec721bbf74253275173dcfa4a9e1f1fb68e65b337d25549f30a29db374bbb4

Hypothesis: in a seeded SIMULATION (2000 releases, seed 7, 1000 labelled
trials per release, true failure rate 0.10 on both arms, e-process alternative
0.15, alpha 0.05, 5 equally spaced looks), symmetric label flipping with
probability e=0.05 raises the e-process gate's false-block rate on an unchanged
release from the e=0 baseline (0.0125 in results/1659) to at least 0.50, because
the observed failure rate becomes 0.135 against a pre-registered baseline of
0.10. The shipped decision rule is unchanged.

Metric: /false_block_rate_by_flip/e_0.05/eprocess.
Expected: increase to at least 0.50 (range 0.5 to 1.0).
Falsifier: an e-process false-block rate at e=0.05 below 0.50 at seed 7, or an
e=0 e-process rate above 0.05.

Result (noisy-gate-sim): at e=0.05 the e-process gate falsely blocked 0.8685 of
unchanged releases (fixed z gate 0.9915), so the hypothesis held. At e=0 the
rates were 0.0165 (e-process) and 0.05 (fixed z), within the falsifier bound.
At e=0.01 they were 0.058 and 0.2225. Observed failure rate at e=0.05 is 0.14
(0.1 x 0.95 + 0.9 x 0.05), not 0.135 as written above. See
results/1727-noisy-gate-sim.json.

## 2026-12-04T17:31:03Z paired-noise-sim proposal:4dd7e65ed46d92e028137bb89063069fee1bd64bc76bb0d3a59d92b029464e32

Hypothesis: in a seeded SIMULATION (2000 releases, seed 7, 1000 labelled
trials per arm, true failure rate 0.10 on both arms, one-sided alpha 0.05, one
final look), the same symmetric label flip with probability e is applied to a
re-measured baseline arm and to the candidate arm. At e=0.05 the paired
two-proportion z gate falsely blocks an unchanged release at a rate between 0.03
and 0.08, because the flip shifts both arms equally, whereas the fixed-baseline
z gate (0.9915 in results/1727-noisy-gate-sim.json) stays above 0.90. The shipped
decision rule is unchanged.

Metric: /false_block_rate_by_flip/e_0.05/paired_z.
Expected: between 0.03 and 0.08.
Falsifier: a paired_z false-block rate at e=0.05 outside 0.03 to 0.08 at seed 7,
or a fixed-baseline z rate at e=0.05 below 0.90.

Result (paired-noise-sim): at e=0.05 the paired z gate falsely blocked 0.0565 of
unchanged releases and the fixed-baseline z gate 0.994, so the hypothesis held.
At e=0 the rates were 0.0505 (paired) and 0.054 (fixed); at e=0.1 they were
0.0625 and 1. See results/1732-paired-noise-sim.json.

## 2026-12-04T17:49:39Z judge-drift-sim proposal:79f8c9176a2be4520febb574f4498293517d57d2ee4950b75396b4b67422ab93

Hypothesis: in a seeded SIMULATION (2000 releases, seed 7, 1000 trials per arm,
true failure rate 0.10 on both arms, one-sided alpha 0.05, one final look), a
per-run judge offset drawn from N(0, 0.01) is added to the observed failure
rate. When baseline and candidate are judged in different runs (independent
offsets) the pooled two-proportion z gate falsely blocks an unchanged release
at a rate between 0.10 and 0.16. When both arms share a run (one shared offset,
baseline re-scored) the same gate stays between 0.03 and 0.08, because the
offset cancels. The shipped decision rule is unchanged.

Metric: /false_block_rate_by_offset_sd/sd_0.01/cross_day_z.
Expected: between 0.10 and 0.16.
Falsifier: a cross_day_z rate at sd 0.01 outside 0.10 to 0.16 at seed 7, or a
same_run_z rate at sd 0.01 outside 0.03 to 0.08.

Result (judge-drift-sim): at sd 0.01 the cross-day z gate falsely blocked 0.13
of unchanged releases and the same-run gate 0.049, so the hypothesis held. At
sd 0 they were 0.0525 and 0.044. See results/1736-judge-drift-sim.json.

## 2026-12-04T18:14:42Z order-bias-sim proposal:a9e9333d0db875c4cc2eab09130b16bde498673f3302bfa74fb85334ab39db8f

Hypothesis: in a seeded SIMULATION (2000 releases, seed 7, 1000 comparisons per
order per release, true quality gap zero), a pairwise judge prefers the first
slot with win probability 0.5 + bias. The one-order gate always presents the
candidate first and ships if the candidate win rate is at least 0.55. The
both-orders gate also presents the candidate second (win probability 0.5 - bias)
and ships only if the win rate clears 0.55 in both orders. At bias 0.10 the
one-order false-ship rate is at least 0.30 and the both-orders false-ship rate
is below 0.05. The shipped decision rule is unchanged.

Metric: /false_ship_rate_one_order_by_bias/0.10.
Expected: at least 0.30 (range 0.30 to 1.0); both-orders below 0.05.
Falsifier: one-order false-ship rate at bias 0.10 below 0.30, or both-orders
false-ship rate at bias 0.10 at or above 0.05, at seed 7.

Result (order-bias-sim): at bias 0.10 the one-order gate falsely shipped 0.9995
of zero-gap releases and the both-orders gate 0, so the hypothesis held. At
bias 0 the one-order rate was 0.0005; at bias 0.05 it was 0.4885. This assumes a
worst-case one-order gate (candidate always first). See
results/1742-order-bias-sim.json.

## 2026-12-04T18:31:32Z cluster-power-sim proposal:2e3a57da19df397d660bf122ad44a8c211ef0af6be233217558cde5a108d6a85

Hypothesis: in a seeded SIMULATION (2000 releases per cell, seed 7, 300
requests per arm in sessions of 20, unit-variance judge scores with a shared
session effect of variance rho, one-sided z gate at nominal 0.05 that treats
requests as independent, true drop zero), the false-block rate at intra-session
correlation rho 0.3 is at least 0.20, against about 0.05 at rho 0. A
design-effect-adjusted gate (variance inflated by 1 + (m-1) rho, rho known) is
reported alongside, with power at a true drop of 0.3. The shipped decision rule
is unchanged.

Metric: /naive_false_block_rate_by_rho/0.3.
Expected: at least 0.20 (range 0.20 to 1.0); about 0.05 at rho 0.
Falsifier: naive false-block rate at rho 0.3 below 0.20, or at rho 0 above
0.08, at seed 7.

Result (cluster-power-sim): at rho 0.3 the i.i.d.-variance gate falsely blocked
0.2545 of zero-drop releases, against 0.0475 at rho 0, so the hypothesis held.
The design-effect-adjusted gate falsely blocked 0.0525 at rho 0.3 and had power
0.4385 at a true drop of 0.3 (naive 0.798, inflated by the false blocks). See
results/1745-cluster-power-sim.json.

## 2026-12-04T18:46:24Z judge-correct-sim proposal:ecb3e74f19cbbf618a7b45835949e921b654a733a5148baa2f130438e51a2acc

Hypothesis: in a seeded SIMULATION (2000 releases, seed 7, 300 canary requests,
true canary failure rate 0.06 equal to the limit, judge TPR 0.90 and FPR 0.10),
a gate that blocks when the raw judge-flagged rate exceeds the limit by a
one-sided z of 1.645 has a type-I error of at least 0.50. A Rogan-Gladen
corrected gate (TPR and FPR estimated on a calibration set of 500 labelled
items, 250 true failures and 250 true passes; delta-method variance including
calibration error) holds type-I error between 0.02 and 0.08. A sweep over
calibration set size is reported alongside. The shipped decision rule is
unchanged.

Metric: /summary/raw_gate_type1_error.
Expected: at least 0.50 (range 0.5 to 1.0); corrected gate in 0.02 to 0.08
(/summary/corrected_gate_type1_error).
Falsifier: raw-gate type-I error below 0.50, or corrected-gate type-I error
outside 0.02 to 0.08 at 500 calibration items, at seed 7.

Result (judge-correct-sim): the raw-rate gate falsely blocked 1.0 of 2000
releases at a true rate equal to the limit (judge TPR 0.9, FPR 0.1), and the
Rogan-Gladen corrected gate with 500 calibration items falsely blocked 0.06, so
the hypothesis held. See results/1749-judge-correct-sim.json.

## 2026-12-04T21:15:20Z judge-kappa-sim proposal:928f28c2ac064a5623ea4f432392eaac483fdc84240f45c1ba1f1309b98e4fe8

Hypothesis: in a seeded SIMULATION (2000 releases per cell, seed 7, 1000
requests per arm, baseline true failure rate 0.06, candidate true rate 0.10,
symmetric judge with TPR = TNR swept so Cohen's kappa against true labels is
0.13, 0.3, 0.5, 0.8 at pooled prevalence 0.08, one-sided two-proportion z gate
at 0.05 on judge flags), the false-pass rate (a real regression not blocked) is
at least 0.80 at kappa 0.13 and at most 0.40 at kappa 0.8, while the
true-label oracle gate false-passes below 0.15 regardless of kappa. The
shipped decision rule is unchanged.

Metric: /false_pass_rate_by_kappa/0.13/judge_paired.
Expected: at least 0.80 (range 0.80 to 1.0).
Falsifier: judge_paired false-pass rate at kappa 0.13 below 0.80, or at kappa
0.8 above 0.40, or oracle gate false-pass at or above 0.15, at seed 7.

Result (judge-kappa-sim): the paired judge-flag gate false-passed 0.8465 of
2000 releases at kappa 0.13 and 0.138 at kappa 0.8, and the true-label oracle
gate false-passed at most 0.047 across all four kappas, so the hypothesis
held. See results/1780-judge-kappa-sim.json.

## 2026-12-04T21:50:00Z ramp-gate-sim proposal:37df9661ee0790167509d67f3683d9c67a445242fa099714eaaa9d3be8b10c1e

Hypothesis: in a seeded SIMULATION (2000 releases per cell, seed 7, 20000
requests per release at 100% traffic, baseline failure rate 0.06 known,
staged ramp 1%/5%/25%/100% with fresh requests per stage, per-stage one-sided
z gate at 0.05 split over four stages), a true regression of +0.04 absolute is
caught before 25% exposure (at the 1% or 5% stage) in at least 0.95 of
releases, a +0.02 regression in between 0.50 and 0.85 of releases, and a null
release is falsely blocked in at most 0.05 of releases. The shipped decision
rule is unchanged.

Metric: /summary/share_caught_before_25pct_exposure_delta_0.04.
Expected: at least 0.95 (range 0.95 to 1.0).
Falsifier: share caught before 25% exposure at +0.04 below 0.95, or at +0.02
outside 0.50 to 0.85, or null false-block above 0.05, at seed 7.

Result (ramp-gate-sim): at +0.04 the share caught before 25% exposure was
0.9955 and at +0.02 it was 0.7125, both inside the stated ranges, but the null
release was falsely blocked at some stage in 0.0605 of 2000 releases, above
the 0.05 bound, so the falsifier fired and the hypothesis is refuted on the
null false-block clause. See results/1786-ramp-gate-sim.json.

## 2026-12-06T04:28:26Z salt-corr-sim proposal:e43fece0051d22e7836452a7d03c547b276c9b9c317bf24e0edc8f11c04410f6

Hypothesis: in a seeded SIMULATION (seed 7, 2000 flag pairs per cell, 20000
sequential user IDs, 1-df chi-squared critical value 3.841 on the 2x2
assignment table), a per-flag salt with a splitmix64-finalised hash rejects
independence in between 0.03 and 0.07 of flag pairs at every rollout
percentage (1, 5, 25, 50), a shared salt rejects in at least 0.99 of pairs at
every percentage, and a per-flag salt with plain FNV-1a reduced mod 100
rejects in more than 0.07 of pairs at at least one percentage. The shipped
decision rule is unchanged.

Metric: /chi2_rejection_by_scheme/0/rejection_share (splitmix64, 50% rollout).
Expected: within 0.03 to 0.07.
Falsifier: splitmix64 rejection share outside 0.03 to 0.07 at any percentage,
or shared-salt share below 0.99 at any percentage, or FNV-1a share at or below
0.07 at every percentage, at seed 7.

Result (salt-corr-sim): splitmix64 rejection shares were 0.0515, 0.0525, 0.051
and 0.0415 at 50, 25, 5 and 1 percent, all inside 0.03 to 0.07; the shared
salt rejected in 1.0 of pairs at every percentage; FNV-1a exceeded 0.07 at
every percentage (0.146 at the lowest, 1 percent). The hypothesis held. See
results/2024-salt-corr-sim.json.

## 2026-12-06T08:22:30Z fixed-floor-sim proposal:e6ba8dd431cbb2fb4ba34d5da18462e1788107dec734b469c03d6b87d9067e12

Hypothesis: in a seeded SIMULATION (seed 7, 2000 releases per cell, 200 eval
items per run, baseline true pass rate 0.80, fixed floor 0.75, run-level offset
drawn from N(0, sd) with sd 0.00 (low) and 0.03 (high)), a planted true drop of
0.05 (true rate 0.75) is passed by the fixed-floor gate in between 0.40 and
0.60 of releases at high noise; the delta-over-baseline gate with a shared-run
baseline (one-sided alpha 0.05) passes it in under 0.40 at high noise; and on
unchanged releases the fixed floor false-blocks under 0.05 at low noise but at
least 0.01 at high noise. A third, paired-rerun gate (baseline measured in two
independent runs, between-run variance estimated from their difference) is
reported without a pre-registered range. The shipped decision rule is
unchanged.

Metric: /gates/fixed_floor/planted_regression_pass_rate_high_noise.
Expected: within 0.40 to 0.60.
Falsifier: a fixed-floor planted-regression pass rate at high noise outside
0.40 to 0.60, or a delta-over-baseline pass rate of that regression at or
above 0.40 at high noise, at seed 7.

Result (fixed-floor-sim): the fixed floor passed the planted 0.05 regression in
0.5375 of releases at high noise (inside 0.40 to 0.60) and false-blocked
unchanged releases at 0.0365 (low noise) and 0.102 (high noise), both as
predicted. The delta-over-baseline gate passed the planted regression in 0.6685
of releases at high noise, at or above 0.40, so the falsifier fired and the
hypothesis is refuted on the delta-gate clause. The paired-rerun gate passed it
in 0.6975. See results/2073-fixed-floor-sim.json.

## 2026-12-06T09:47:02Z canary-hold-sim proposal:5f9e63e174d60afe28d2881d0a53110d966f9dc517284ae46a131fbb51e503f9

Hypothesis: in a seeded SIMULATION (seed 7, 4000 releases per cell, discordant
share 0.20, true drop 0.05 in the old-pass/new-fail direction, one-sided exact
McNemar alpha 0.05), a two-way Pass/Block gate at canary size 50 passes the
planted regression (miss rate) in 0.85 to 0.96 of releases; a three-way gate
that holds when n is below the 80%-power size for the drop turns at least 0.80
of those silent passes into Holds at n=50 and none at n=800 where the gate is
resolved; unchanged releases are blocked in under 0.05 of cases at every n. The
shipped decision rule is unchanged.

Metric: /grid/0/miss_rate.
Expected: within 0.85 to 0.96.
Falsifier: a two-way miss rate at n=50 outside 0.85 to 0.96, or a three-way gate
converting under 0.80 of n=50 silent passes to Hold, or an unchanged-release
false-block rate of 0.05 or more at any n, at seed 7.

Result (canary-hold-sim): the two-way miss rate at n=50 was 0.88825 (inside
0.85 to 0.96). The three-way gate (required n 527) turned 1.0 of those silent
passes into Holds at n=50 and 0.0 at n=800, where the two-way miss rate was
0.073. Unchanged-release false-block rates were 0.0275, 0.0325, 0.03825, 0.04
and 0.0475 for n=50 to 800, all under 0.05. All predictions held. See
results/2090-canary-hold-sim.json.

## 2026-12-06T12:34:30Z canary-mde proposal:148df940cbbd62b5f279fdf3cd6e1cb93f8a80e574c99308576b675819f65161

Hypothesis: in a seeded SIMULATION (seed 7, 2000 replicates per cell, one-sided
exact McNemar alpha 0.05, drop grid step 0.005, discordant share 0.20), the
minimum detectable drop (smallest planted old-pass/new-fail drop rejected in at
least 0.80 of replicates) at slice size n=500 lies between 0.045 and 0.07, the
value at n=100 is at least twice the value at n=500, and at discordant share
0.10 the value at n=500 is below the value at discordant share 0.20. The
shipped decision rule is unchanged.

Metric: /grid/0/min_detectable_drop (grid[0] is n=500, discordant share 0.20).
Expected: within 0.045 to 0.07.
Falsifier: min_detectable_drop at n=500, discordant share 0.20 outside 0.045 to
0.07, or the n=100 value under twice the n=500 value, or the discordant 0.10
value at n=500 not below the 0.20 value, at seed 7.

Result (canary-mde): min_detectable_drop at n=500, discordant share 0.20 was
0.055 (inside 0.045 to 0.07); at n=100 it was 0.12, over twice the n=500 value;
at discordant share 0.10 and n=500 it was 0.04, below the 0.20 value. All
predictions held. See results/2117-canary-mde.json.
