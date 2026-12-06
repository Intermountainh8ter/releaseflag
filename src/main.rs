//! releaseflag CLI.
//!
//! `decide --config release.json` aggregates upstream verdicts and
//! prints the Report JSON. Exit code: 0 Pass, 1 Hold, 2 Block.

use clap::{Parser, Subcommand};
use releaseflag::{aggregate, Decision, ReleaseConfig};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "releaseflag",
    version,
    about = "Release-time aggregator across the bench suite"
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Aggregate upstream verdicts and print the Report. Exit 0/1/2
    /// for Pass/Hold/Block.
    Decide {
        /// Path to the release config JSON.
        #[arg(long)]
        config: PathBuf,
    },
    /// Sweep removal of gate verdict files under error/hold/block
    /// missing-gate policies and write the results JSON.
    MissingSweep {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate noisy healthy-gate readings: single reading vs majority window.
    WindowSim {
        #[arg(long, default_value_t = 1000)]
        runs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate one truly bad gate among healthy ones: miss rate of single reading vs window.
    MissSim {
        #[arg(long, default_value_t = 1000)]
        runs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate max-rank vs evidence-first rule disagreement under thin evidence.
    RuleCompare {
        #[arg(long, default_value_t = 1000)]
        runs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Sweep the thin-evidence boundary (under 10 vs under 11 paired items) on the rule comparison.
    BoundarySweep {
        #[arg(long, default_value_t = 1000)]
        runs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Compare evidence-first rules keyed on total paired items vs discordant pairs.
    DiscordantSweep {
        #[arg(long, default_value_t = 1000)]
        runs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Compare a one-sided normal-approximation verdict with an exact binomial verdict.
    ExactVsNormal {
        #[arg(long, default_value_t = 1000)]
        runs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Compare a one-sided mid-p binomial verdict with an exact binomial verdict.
    MidpVsExact {
        #[arg(long, default_value_t = 1000)]
        runs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Compare a one-sided continuity-corrected normal verdict with an exact binomial verdict.
    ContinuityVsExact {
        #[arg(long, default_value_t = 1000)]
        runs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate any-block vs strict-majority-block merge of N noisy upstream sources.
    MergeSim {
        #[arg(long, default_value_t = 1000)]
        runs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate any-block false-block rate over N correlated gates at a fixed marginal rate.
    CorrGateSim {
        #[arg(long, default_value_t = 1000)]
        runs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate any-fail vs strict-majority-fail gate false-block rate when some tests are defective.
    DefectGateSim {
        #[arg(long, default_value_t = 1000)]
        runs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate retry-until-pass false-pass rate when reruns share a failure draw.
    RetryGateSim {
        #[arg(long, default_value_t = 1000)]
        runs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate the chance floor of an any-block aggregate of input-ignoring gates.
    ObliviousGateSim {
        #[arg(long, default_value_t = 2000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a fixed-horizon failure-rate gate checked at k interim looks under a true null.
    PeekingGateSim {
        #[arg(long, default_value_t = 2000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a likelihood-ratio e-process gate under peeking, beside the fixed z gate.
    EprocessGateSim {
        #[arg(long, default_value_t = 2000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate symmetric label flipping on an unchanged release: false-block rate of the e-process and z gates.
    NoisyGateSim {
        #[arg(long, default_value_t = 2000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a fixed paired canary under a one-sided exact McNemar gate: two-way Pass/Block vs three-way gate with Hold below the 80%-power size.
    CanaryHoldSim {
        #[arg(long, default_value_t = 4000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate the minimum detectable planted drop of a paired canary under a one-sided exact McNemar gate, by slice size and discordant share.
    CanaryMde {
        #[arg(long, default_value_t = 2000)]
        replicates: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a per-run judge offset: cross-day z gate vs same-run re-scored z gate.
    JudgeDriftSim {
        #[arg(long, default_value_t = 2000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate intra-session correlation: i.i.d.-variance z gate vs design-effect-adjusted z gate.
    ClusterPowerSim {
        #[arg(long, default_value_t = 2000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a judge with stated TPR/FPR: raw-rate gate vs Rogan-Gladen corrected gate.
    JudgeCorrectSim {
        #[arg(long, default_value_t = 2000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a symmetric judge swept by Cohen's kappa: false-pass rate of a judge-flag gate vs a true-label oracle gate.
    JudgeKappaSim {
        #[arg(long, default_value_t = 2000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a 1%/5%/25%/100% staged canary with a per-stage z gate: share of regressions caught before 25% exposure.
    RampGateSim {
        #[arg(long, default_value_t = 2000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate assignment correlation between two percentage-rollout flags under three salt schemes.
    SaltCorrSim {
        #[arg(long, default_value_t = 2000)]
        pairs: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a judge position bias: one-order ship gate vs both-orders-must-agree gate.
    OrderBiasSim {
        #[arg(long, default_value_t = 2000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate symmetric label flipping on both arms: paired two-proportion z gate vs fixed-baseline z gate.
    PairedNoiseSim {
        #[arg(long, default_value_t = 2000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a fixed floor, a delta-over-baseline gate and a paired-rerun gate on a planted regression.
    FixedFloorSim {
        #[arg(long, default_value_t = 2000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a naive no-significant-difference rule beside a TOST non-inferiority gate.
    TostGateSim {
        #[arg(long, default_value_t = 20000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate a TOST gate whose margin is derived from the data against a fixed margin.
    TostDataMarginSim {
        #[arg(long, default_value_t = 20000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate an aggregate-only pass^k release gate beside one with a per-row flip budget.
    RowflipGateSim {
        #[arg(long, default_value_t = 20000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Simulate the row-flip gate on clean releases (no regressed rows).
    CleanreleaseGateSim {
        #[arg(long, default_value_t = 20000)]
        releases: u32,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Print the version banner and exit.
    Version,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::Decide { config } => {
            let text = std::fs::read_to_string(&config)?;
            let cfg: ReleaseConfig = serde_json::from_str(&text)?;
            let base_dir = config
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("."));
            match aggregate(&cfg, &base_dir) {
                Ok(report) => {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                    match report.decision {
                        Decision::Pass => {}
                        Decision::Hold => std::process::exit(1),
                        Decision::Block => std::process::exit(2),
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(3);
                }
            }
        }
        Cmd::MissingSweep { config, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let text = std::fs::read_to_string(&config)?;
            let cfg: ReleaseConfig = serde_json::from_str(&text)?;
            let base = config
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("."));
            let sweep =
                releaseflag::missing::missing_sweep(&cfg, &base).map_err(|e| anyhow::anyhow!(e))?;
            let doc = serde_json::json!({
                "missing_sweep": sweep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [0],
                    "command": format!("releaseflag missing-sweep --config {} --out {}", config.display(), out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "projects/ai/releaseflag/examples/release-check/release-config.json", "license": "MIT (in-repo committed fixtures)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::WindowSim { runs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::window::window_sim(runs, seed, 3, 0.05, 5, 3);
            let doc = serde_json::json!({
                "window": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag window-sim --runs {runs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::MissSim { runs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::window::miss_sim(runs, seed, 3, 0.7, 0.05, 5, 3);
            let doc = serde_json::json!({
                "miss": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag miss-sim --runs {runs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::RuleCompare { runs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::rulecompare::rule_compare(
                runs,
                seed,
                3,
                0.7,
                0.05,
                &[5, 10, 20, 40],
                10,
            );
            let doc = serde_json::json!({
                "rule_disagreement": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag rule-compare --runs {runs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::BoundarySweep { runs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::rulecompare::boundary_sweep(
                runs,
                seed,
                3,
                0.7,
                0.05,
                &[5, 10, 20, 40],
                10,
            );
            let doc = serde_json::json!({
                "boundary_sweep": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag boundary-sweep --runs {runs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::DiscordantSweep { runs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::rulecompare::discordant_sweep(
                runs,
                seed,
                3,
                0.7,
                0.05,
                &[5, 10, 20, 40],
                0.2,
                10,
                6,
            );
            let doc = serde_json::json!({
                "discordant_sweep": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag discordant-sweep --runs {runs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::ExactVsNormal { runs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep =
                releaseflag::exactnormal::exact_vs_normal(runs, seed, 6, 25, 0.7, 1.645, 0.05);
            let doc = serde_json::json!({
                "exact_vs_normal": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag exact-vs-normal --runs {runs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::MidpVsExact { runs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::midp::midp_vs_exact(runs, seed, 6, 25, 0.7, 0.05);
            let doc = serde_json::json!({
                "midp_vs_exact": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag midp-vs-exact --runs {runs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::ContinuityVsExact { runs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep =
                releaseflag::continuity::continuity_vs_exact(runs, seed, 6, 25, 0.7, 1.645, 0.05);
            let doc = serde_json::json!({
                "continuity_vs_exact": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag continuity-vs-exact --runs {runs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::MergeSim { runs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::mergesim::merge_sim(runs, seed, &[1, 2, 3, 4, 8, 16], 0.10);
            let doc = serde_json::json!({
                "merge": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag merge-sim --runs {runs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::CorrGateSim { runs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::corrgate::corr_gate_sim(
                runs,
                seed,
                &[1, 2, 4, 8, 16],
                &[0.0, 0.25, 0.5, 0.75, 1.0],
                0.10,
            );
            let doc = serde_json::json!({
                "corr": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag corr-gate-sim --runs {runs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::DefectGateSim { runs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::defectgate::defect_gate_sim(
                runs,
                seed,
                &[1, 2, 4, 8, 16],
                &[0.0, 0.05, 0.1, 0.2, 0.3],
                0.05,
            );
            let doc = serde_json::json!({
                "defective": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag defect-gate-sim --runs {runs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::RetryGateSim { runs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::retrygate::retry_gate_sim(
                runs,
                seed,
                &[1, 2, 4, 8],
                &[0.0, 0.25, 0.5, 0.75, 1.0],
                0.3,
            );
            let doc = serde_json::json!({
                "retry": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag retry-gate-sim --runs {runs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::ObliviousGateSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep =
                releaseflag::oblivious::oblivious_gate_sim(releases, seed, &[1, 2, 4, 8, 16], 0.1);
            let doc = serde_json::json!({
                "oblivious": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag oblivious-gate-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::PeekingGateSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::peeking::peeking_gate_sim(
                releases,
                seed,
                &[1, 2, 5, 10, 20],
                1000,
                0.1,
                0.05,
            );
            let doc = serde_json::json!({
                "peeking": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag peeking-gate-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::EprocessGateSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::eprocess::eprocess_gate_sim(
                releases,
                seed,
                &[1, 2, 5, 10, 20],
                1000,
                0.1,
                0.15,
                0.13,
                0.05,
            );
            let doc = serde_json::json!({
                "eprocess": rep,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag eprocess-gate-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::CanaryHoldSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::canaryhold::canary_hold_sim(
                releases,
                seed,
                &[50, 100, 200, 400, 800],
                0.20,
                0.05,
                0.05,
            );
            let doc = serde_json::json!({
                "grid": rep.grid,
                "config": {"releases": rep.releases, "discordant_share": rep.discordant_share, "true_drop": rep.true_drop, "alpha": rep.alpha, "required_n": rep.required_n},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag canary-hold-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::CanaryMde {
            replicates,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::canarymde::canary_mde(
                replicates,
                seed,
                &[
                    (500, 0.20),
                    (100, 0.20),
                    (500, 0.10),
                    (50, 0.20),
                    (200, 0.20),
                    (1000, 0.20),
                ],
                0.005,
                0.05,
                0.8,
            );
            let doc = serde_json::json!({
                "grid": rep.grid,
                "config": {"replicates": rep.replicates, "alpha": rep.alpha, "target_power": rep.target_power, "drop_step": rep.drop_step},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag canary-mde --replicates {replicates} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::NoisyGateSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::noisygate::noisy_gate_sim(
                releases,
                seed,
                &[0.0, 0.01, 0.02, 0.05, 0.1],
                1000,
                5,
                0.1,
                0.15,
                0.05,
            );
            let doc = serde_json::json!({
                "false_block_rate_by_flip": rep.false_block_rate_by_flip,
                "config": {"releases": rep.releases, "obs_per_release": rep.obs_per_release, "looks": rep.looks, "baseline_rate": rep.baseline_rate, "alternative_rate": rep.alternative_rate, "alpha": rep.alpha, "flip_probabilities": rep.flip_probabilities},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag noisy-gate-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::JudgeDriftSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::judgedrift::judge_drift_sim(
                releases,
                seed,
                &[0.0, 0.005, 0.01, 0.02],
                1000,
                0.1,
                0.05,
            );
            let doc = serde_json::json!({
                "false_block_rate_by_offset_sd": rep.false_block_rate_by_offset_sd,
                "config": {"releases": rep.releases, "obs_per_arm": rep.obs_per_arm, "true_rate": rep.true_rate, "alpha": rep.alpha, "offset_sds": rep.offset_sds},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag judge-drift-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::ClusterPowerSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::clusterpower::cluster_power_sim(
                releases,
                seed,
                &[0.0, 0.1, 0.3, 0.5],
                300,
                20,
                0.3,
                1.645,
            );
            let doc = serde_json::json!({
                "naive_false_block_rate_by_rho": rep.naive_false_block_rate_by_rho,
                "adjusted_false_block_rate_by_rho": rep.adjusted_false_block_rate_by_rho,
                "naive_power_by_rho": rep.naive_power_by_rho,
                "adjusted_power_by_rho": rep.adjusted_power_by_rho,
                "config": {"releases": rep.releases, "requests_per_arm": rep.requests_per_arm, "session_size": rep.session_size, "z_critical": rep.z_critical, "true_drop": rep.true_drop, "rhos": rep.rhos},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag cluster-power-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::JudgeCorrectSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::judgecorrect::judge_correct_sim(
                releases, seed, 300, 0.06, 0.9, 0.1, 1.645, 500, &[100, 250, 500, 1000, 4000],
            );
            let doc = serde_json::json!({
                "summary": {
                    "raw_gate_type1_error": rep.raw_gate_type1_error,
                    "corrected_gate_type1_error": rep.corrected_gate_type1_error,
                },
                "corrected_type1_by_calibration_items": rep.corrected_type1_by_calibration_items,
                "config": {"releases": rep.releases, "canary_requests": rep.canary_requests, "true_rate": rep.true_rate, "limit": rep.limit, "tpr": rep.tpr, "fpr": rep.fpr, "z_critical": rep.z_critical, "calibration_items": rep.calibration_items},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag judge-correct-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::JudgeKappaSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::judgekappa::judge_kappa_sim(
                releases,
                seed,
                &[0.13, 0.3, 0.5, 0.8],
                1000,
                0.06,
                0.10,
            );
            let doc = serde_json::json!({
                "false_pass_rate_by_kappa": rep.false_pass_rate_by_kappa,
                "accuracy_by_kappa": rep.accuracy_by_kappa,
                "config": {"releases": rep.releases, "requests_per_arm": rep.requests_per_arm, "baseline_rate": rep.baseline_rate, "candidate_rate": rep.candidate_rate, "z_critical": rep.z_critical, "kappas": rep.kappas},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag judge-kappa-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::RampGateSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::rampgate::ramp_gate_sim(
                releases,
                seed,
                &[0.0, 0.02, 0.04],
                20000,
                0.06,
            );
            let doc = serde_json::json!({
                "summary": rep.summary,
                "first_block_share_by_stage": rep.first_block_share_by_stage,
                "config": {"releases": rep.releases, "requests_at_full_traffic": rep.requests_at_full_traffic, "baseline_rate": rep.baseline_rate, "z_critical": rep.z_critical, "deltas": rep.deltas, "stages": releaseflag::rampgate::STAGES},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag ramp-gate-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::SaltCorrSim { pairs, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let cells = releaseflag::saltcorr::salt_corr_sim(pairs, seed);
            let doc = serde_json::json!({
                "chi2_rejection_by_scheme": cells,
                "config": {"pairs": pairs, "users": releaseflag::saltcorr::USERS, "chi2_critical_1df_05": releaseflag::saltcorr::CHI2_CRITICAL_1DF_05, "percentages": releaseflag::saltcorr::PERCENTAGES},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag salt-corr-sim --pairs {pairs} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::OrderBiasSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::orderbias::order_bias_sim(
                releases,
                seed,
                &[0.0, 0.05, 0.1, 0.15],
                1000,
                0.55,
            );
            let doc = serde_json::json!({
                "false_ship_rate_one_order_by_bias": rep.false_ship_rate_one_order_by_bias,
                "false_ship_rate_both_orders_by_bias": rep.false_ship_rate_both_orders_by_bias,
                "config": {"releases": rep.releases, "comparisons_per_order": rep.comparisons_per_order, "ship_threshold": rep.ship_threshold, "biases": rep.biases},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag order-bias-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::PairedNoiseSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::pairednoise::paired_noise_sim(
                releases,
                seed,
                &[0.0, 0.01, 0.02, 0.05, 0.1],
                1000,
                0.1,
                0.05,
            );
            let doc = serde_json::json!({
                "false_block_rate_by_flip": rep.false_block_rate_by_flip,
                "config": {"releases": rep.releases, "obs_per_arm": rep.obs_per_arm, "true_rate": rep.true_rate, "alpha": rep.alpha, "flip_probabilities": rep.flip_probabilities},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag paired-noise-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::FixedFloorSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::fixedfloor::fixed_floor_sim(releases, seed);
            let doc = serde_json::json!({
                "gates": {
                    "fixed_floor": rep.fixed_floor,
                    "delta_baseline": rep.delta_baseline,
                    "paired_rerun": rep.paired_rerun,
                },
                "config": {"releases": releases, "items_per_run": releaseflag::fixedfloor::ITEMS, "baseline_true_rate": releaseflag::fixedfloor::BASE_RATE, "fixed_floor": releaseflag::fixedfloor::FLOOR, "planted_drop": releaseflag::fixedfloor::DROP, "run_offset_sd_low": releaseflag::fixedfloor::SD_LOW, "run_offset_sd_high": releaseflag::fixedfloor::SD_HIGH},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag fixed-floor-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::TostGateSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep =
                releaseflag::tost::tost_gate_sim(releases, seed, &[3, 5, 10, 20], 0.03, 0.02, 0.05);
            let doc = serde_json::json!({
                "false_pass_rate_at_margin": rep.false_pass_rate_at_margin,
                "power_at_zero_gap": rep.power_at_zero_gap,
                "config": {"releases": rep.releases, "run_sd": rep.run_sd, "margin": rep.margin, "alpha": rep.alpha, "run_counts": rep.run_counts, "note": rep.pass_rate_at_zero_gap_naive_note},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("releaseflag tost-gate-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::TostDataMarginSim {
            releases,
            seed,
            out,
        } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::tost::tost_data_margin_sim(
                releases,
                seed,
                &[3, 5, 10, 20],
                0.03,
                0.02,
                1.0,
                0.05,
            );
            let doc = serde_json::json!({
                "false_equivalent_rate_data_margin": rep.false_equivalent_rate_data_margin,
                "false_equivalent_rate_fixed_margin": rep.false_equivalent_rate_fixed_margin,
                "mean_data_margin": rep.mean_data_margin,
                "config": {"releases": rep.releases, "run_sd": rep.run_sd, "intended_margin": rep.intended_margin, "margin_sd_multiple": rep.margin_sd_multiple, "alpha": rep.alpha, "run_counts": rep.run_counts},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("cargo run --release --locked -q -- tost-data-margin-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::RowflipGateSim { releases, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::rowflip::rowflip_gate_sim(releases, seed, 60, 6, 8, 3, 0.3, 0.05, 0.25, 2);
            let doc = serde_json::json!({
                "gate": {"ship_rate_with_row_regression": {"aggregate_only": rep.ship_rate_aggregate_only, "row_flip_budget": rep.ship_rate_row_budget}},
                "mean_rows_flagged": rep.mean_rows_flagged,
                "config": {"releases": rep.releases, "tasks": rep.tasks, "regressed_tasks": rep.regressed_tasks, "trials": rep.trials, "k": rep.k, "regress_drop": rep.regress_drop, "other_gain": rep.other_gain, "row_drop_threshold": rep.row_drop_threshold, "row_budget": rep.row_budget},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("cargo run --release --locked -q -- rowflip-gate-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::CleanreleaseGateSim { releases, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let rep = releaseflag::rowflip::cleanrelease_gate_sim(releases, seed, 60, 8, 3, 0.05, 0.25, 2);
            let doc = serde_json::json!({
                "arms": {"clean_release": {"block_rate": rep.block_rate_row_budget, "block_rate_aggregate_only": rep.block_rate_aggregate_only, "block_rate_row_flip_budget": rep.block_rate_row_budget}},
                "mean_rows_flagged": rep.mean_rows_flagged,
                "config": {"releases": releases, "tasks": 60, "regressed_tasks": 0, "trials": 8, "k": 3, "other_gain": 0.05, "row_drop_threshold": 0.25, "row_budget": 2},
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("cargo run --release --locked -q -- cleanrelease-gate-sim --releases {releases} --seed {seed} --out {}", out.display()),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "seeded in-process simulation, no external data", "license": "MIT (in-repo)"}]
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)? + "\n")?;
        }
        Cmd::Version => println!("releaseflag {}", env!("CARGO_PKG_VERSION")),
    }
    Ok(())
}

/// UTC ISO-8601 timestamp from the system clock (no extra dependency).
fn chrono_free_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}
