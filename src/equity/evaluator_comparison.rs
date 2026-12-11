//! B2 adapter verification and separately gated structural/genuine experiments.
//! This module exists only in the unit-test build.
use super::*;
use crate::evaluator::evaluate_seven_candidate;
use std::time::Duration;

fn combo(a: &str, b: &str) -> Combo {
    Combo::new(Card::parse(a).unwrap(), Card::parse(b).unwrap()).unwrap()
}
fn board(cards: [&str; 5]) -> [Card; 5] {
    cards.map(|s| Card::parse(s).unwrap())
}
fn ids_combo(ids: [u8; 2]) -> Combo {
    let [a, b] = ids.map(|id| Card::try_from_id(id).unwrap());
    Combo::new(a, b).unwrap()
}
fn counts(wins: u64, losses: u64, ties: u64, total_boards: u64) -> EquityResult {
    EquityResult {
        wins,
        losses,
        ties,
        total_boards,
    }
}
fn control(flag: &AtomicBool) -> EquityControl<'_> {
    EquityControl::new(flag, Instant::now() + Duration::from_secs(30))
}

#[test]
fn adapter_suite() {
    let started = Instant::now();
    let h = combo("Ac", "Ad");
    let v = combo("Kh", "Ks");
    let live = AtomicBool::new(false);
    let stopped = AtomicBool::new(true);
    let active = control(&live);
    let expired = EquityControl::new(&live, Instant::now());
    let both = EquityControl::new(&stopped, Instant::now());
    let mut scenarios = 0;
    let mut entries = [0u64; 2];
    let mut legal = [0u64; 2];
    let mut callbacks = 0;
    for candidate in [false, true] {
        // A: rejected explicit reference/direct candidate boundaries, zero ranks.
        for (villain, ctl, expected) in [
            (
                h,
                &both,
                EquityError::OverlappingHoleCards { card: h.cards()[0] },
            ),
            (
                combo("Kc", "Ac"),
                &both,
                EquityError::OverlappingHoleCards { card: h.cards()[0] },
            ),
            (
                v,
                &both,
                EquityError::Cancelled {
                    completed_boards: 0,
                },
            ),
            (
                v,
                &expired,
                EquityError::DeadlineExceeded {
                    completed_boards: 0,
                },
            ),
        ] {
            scenarios += 1;
            let result = if candidate {
                exact_equity_with(h, villain, ctl, evaluate_seven_candidate)
            } else {
                reference_equity(h, villain, ctl)
            };
            assert_eq!(result, Err(expected));
        }
        let index = usize::from(candidate);
        let mut evaluator = |cards| {
            callbacks += 1;
            entries[index] += 1;
            let result = if candidate {
                evaluate_seven_candidate(cards)
            } else {
                reference_hand(cards)
            };
            if result.is_ok() {
                legal[index] += 1;
            }
            result
        };
        // B: independently reasoned literal poker outcomes.
        for (hero, villain, cards, expected) in [
            (
                combo("Kh", "Ks"),
                h,
                ["2c", "3d", "7h", "9s", "Jc"],
                Outcome::Less,
            ),
            (
                combo("Ah", "Kh"),
                combo("Qc", "Qd"),
                ["2h", "5h", "9h", "Js", "3c"],
                Outcome::Greater,
            ),
            (
                combo("As", "Qd"),
                combo("Ah", "Jd"),
                ["Ac", "7s", "6h", "4c", "2d"],
                Outcome::Greater,
            ),
            (
                combo("2c", "3d"),
                combo("4c", "5d"),
                ["Th", "Jh", "Qh", "Kh", "Ah"],
                Outcome::Equal,
            ),
            (
                combo("As", "2d"),
                combo("Kc", "Kd"),
                ["3c", "4h", "5s", "9d", "Jh"],
                Outcome::Greater,
            ),
            (
                h,
                combo("Kc", "Kd"),
                ["Ah", "Kh", "2c", "2d", "3s"],
                Outcome::Greater,
            ),
            (
                combo("As", "2d"),
                combo("Kh", "3d"),
                ["9c", "9d", "9h", "9s", "4c"],
                Outcome::Greater,
            ),
            (
                combo("Qc", "3c"),
                combo("Jc", "4c"),
                ["Ac", "Ad", "Kc", "Kd", "2s"],
                Outcome::Greater,
            ),
        ] {
            scenarios += 1;
            assert_eq!(
                board_outcome_with(hero, villain, board(cards), &mut evaluator),
                Ok(expected)
            );
        }
        // C: first-hand, second-hand and repeated board-card failures.
        for (cards, duplicate) in [
            (["Ac", "2d", "3h", "4s", "8c"], "Ac"),
            (["Kh", "2d", "3h", "4s", "8c"], "Kh"),
            (["2c", "2d", "3h", "4s", "2c"], "2c"),
        ] {
            scenarios += 1;
            let cards = board(cards);
            assert_eq!(
                board_outcome_with(h, v, cards, &mut evaluator),
                Err(EquityError::EvaluatorFailure {
                    source: EvalError::DuplicateCard(Card::parse(duplicate).unwrap()),
                    board: cards
                })
            );
        }
        // D: yielded is not completed; no full board traversal.
        let cards = [
            board(["2c", "3d", "7h", "9s", "Jc"]),
            board(["2h", "5h", "9h", "Js", "3c"]),
            board(["2c", "5h", "8s", "9c", "Jh"]),
        ];
        let cancelled = AtomicBool::new(false);
        let ctl = control(&cancelled);
        let mut visits = 0;
        let iter = cards.into_iter().inspect(|_| {
            visits += 1;
            if visits == 3 {
                cancelled.store(true, Ordering::Relaxed);
            }
        });
        scenarios += 1;
        assert_eq!(
            run_boards_with(h, v, iter, &ctl, &mut evaluator),
            Err(EquityError::Cancelled {
                completed_boards: 2
            })
        );
        assert_eq!(visits, 3);
        for length in [2, 0] {
            scenarios += 1;
            assert_eq!(
                run_boards_with(
                    h,
                    v,
                    cards.into_iter().take(length),
                    &active,
                    &mut evaluator
                ),
                Err(EquityError::BoardCountMismatch {
                    expected: EXPECTED_BOARDS,
                    observed: length as u64
                })
            );
        }
    }
    // E: synthetic complete-only publication and atomic counter/error behavior.
    let complete = counts(5, EXPECTED_BOARDS - 6, 1, EXPECTED_BOARDS);
    scenarios += 1;
    assert_eq!(publish(complete, &active), Ok(complete));
    scenarios += 1;
    assert_eq!(
        publish(complete, &both),
        Err(EquityError::Cancelled {
            completed_boards: EXPECTED_BOARDS
        })
    );
    scenarios += 1;
    assert_eq!(
        publish(complete, &expired),
        Err(EquityError::DeadlineExceeded {
            completed_boards: EXPECTED_BOARDS
        })
    );
    scenarios += 1;
    let mut small = counts(0, 0, 0, 0);
    for o in [Outcome::Greater, Outcome::Less, Outcome::Equal] {
        small.record(o).unwrap();
    }
    assert_eq!(small, counts(1, 1, 1, 3));
    assert_eq!(
        publish(small, &active),
        Err(EquityError::BoardCountMismatch {
            expected: EXPECTED_BOARDS,
            observed: 3
        })
    );
    scenarios += 1;
    let mut overflow = counts(u64::MAX, 0, 0, 0);
    let original = overflow;
    assert!(matches!(
        overflow.record(Outcome::Greater),
        Err(EquityError::CounterInvariantViolation { .. })
    ));
    assert_eq!(overflow, original);
    for fail_at in [1, 2] {
        scenarios += 1;
        let cards = board(["2c", "3d", "7h", "9s", "Jc"]);
        let mut calls = 0;
        let mut evaluator = |cards| {
            calls += 1;
            callbacks += 1;
            if calls == fail_at {
                return Err(EvalError::InvalidCardCount(4));
            }
            entries[0] += 1;
            legal[0] += 1;
            reference_hand(cards)
        };
        assert_eq!(
            board_outcome_with(h, v, cards, &mut evaluator),
            Err(EquityError::EvaluatorFailure {
                source: EvalError::InvalidCardCount(4),
                board: cards
            })
        );
        assert_eq!(calls, fail_at);
    }
    scenarios += 1;
    assert!(matches!(
        exact_equity_with(h, h, &active, |_| panic!("overlap evaluated")),
        Err(EquityError::OverlappingHoleCards { .. })
    ));
    scenarios += 1;
    assert_eq!(
        exact_equity_with(h, v, &both, |_| panic!("cancel evaluated")),
        Err(EquityError::Cancelled {
            completed_boards: 0
        })
    );
    assert_eq!(
        (scenarios, entries, legal, callbacks),
        (45, [29, 28], [26, 25], 59)
    );
    assert!(started.elapsed() < Duration::from_secs(30));
    // Fixed arrays, closures and stack frames conservatively below 64KiB.
    let scoped_bound = 65536usize;
    assert!(scoped_bound < 32 << 20);
    println!(
        "B2_ADAPTER scenarios={scenarios} reference={} candidate={} callbacks={callbacks} reference_five_charge={} elapsed={:?} scoped_bound={scoped_bound} output_limit=1048576",
        entries[0],
        entries[1],
        legal[0] * 21,
        started.elapsed()
    );
}

#[test]
#[ignore = "B2 approved prefix selector only; zero evaluator/equity calls"]
fn select_representatives() {
    use crate::{
        chance::PrivateDeal,
        combos::all_combos,
        game::Position,
        matchup_symmetry::{CanonicalMapping, MatchupOrientation, StructuralBudget},
    };
    let start = Instant::now();
    let mut budget =
        StructuralBudget::new(4900, 235200, Duration::from_secs(30), 32 << 20).unwrap();
    let mut mappings = Vec::with_capacity(4900);
    let mut checks = 0;
    for hero in all_combos().take(4) {
        for villain in all_combos() {
            checks += 1;
            assert!(start.elapsed() < Duration::from_secs(30));
            if hero.compatible(villain) {
                mappings.push(
                    CanonicalMapping::new(PrivateDeal::new(hero, villain).unwrap(), &mut budget)
                        .unwrap(),
                );
            }
        }
    }
    assert_eq!(checks, 5304);
    assert_eq!(mappings.len(), 4900);
    assert_eq!(budget.usage().transformations, 235200);
    assert!(
        mappings.capacity() * std::mem::size_of::<CanonicalMapping>()
            + budget.usage().peak_scoped_bytes
            + 65536
            < 32 << 20
    );
    let mut chosen = Vec::with_capacity(6);
    for orbit in [6, 8, 12, 24, 48] {
        chosen.push(
            mappings
                .iter()
                .filter(|m| m.orbit_size() == orbit && (orbit != 12 || !m.is_self_reversing()))
                .min_by_key(|m| m.canonical().tuple())
                .copied()
                .expect("prefix lacks required slot; stop"),
        );
    }
    let extra = mappings
        .iter()
        .filter(|m| m.is_self_reversing() && !chosen.iter().any(|c| c.canonical() == m.canonical()))
        .min_by_key(|m| m.canonical().tuple())
        .copied()
        .expect("prefix lacks distinct self reversal; stop");
    chosen.push(extra);
    for (i, m) in chosen.iter().enumerate() {
        let tuple = m.canonical().tuple();
        let original = m.original();
        let [a, b] = original.hand(Position::SmallBlindButton).cards();
        let [c, d] = original.hand(Position::BigBlind).cards();
        assert_eq!([a.id(), b.id(), c.id(), d.id()], tuple);
        assert_eq!(m.orientation(), MatchupOrientation::Preserved);
        assert!([tuple[0], tuple[1]] <= [0, 4]);
        assert!(!chosen[..i].iter().any(|c| c.canonical() == m.canonical()));
        println!(
            "B2_SELECTION slot={} tuple={tuple:?} key={} orbit={} self_reversing={} hero={a} {b} villain={c} {d} orientation=Preserved",
            i + 1,
            m.canonical().key(),
            m.orbit_size(),
            m.is_self_reversing()
        );
    }
    println!(
        "B2_SELECTOR checks={checks} mappings={} transformations={} elapsed={:?} prefix_certificate=all_omitted_hero_pairs_gt_0_4",
        mappings.len(),
        budget.usage().transformations,
        start.elapsed()
    );
}

// Literal output of the single approved selector invocation. No mapping at runtime.
// (canonical tuple, canonical key, orbit size, self reversal).
const CASES: [([u8; 4], u32, usize, bool); 6] = [
    ([0, 1, 2, 3], 101, 6, true),
    ([0, 4, 8, 12], 4361, 8, false),
    ([0, 1, 4, 5], 198, 12, false),
    ([0, 1, 2, 6], 104, 24, false),
    ([0, 1, 2, 4], 102, 48, false),
    ([0, 4, 1, 5], 4032, 12, true),
];
const RUN_ID: &str = "b2-752366b-six-minima-01";
const PLAN_ID: &str = "B2-six-minima-alternating-v1";
const CALL_SECONDS: u64 = 115;
const BODY_SECONDS: u64 = 1560;
const ADMISSION_SECONDS: u64 = 120;
const EVIDENCE_LIMIT: usize = 16 << 20;
const SCOPED_LIMIT: usize = 256 << 20;

// Fixed-size results/timings, a single bounded record, stdout buffering and stack
// scratch are charged a conservative 256KiB margin. This is not process RSS.
struct Evidence {
    output: std::io::Stdout,
    bytes: usize,
}
impl Evidence {
    fn record(&mut self, text: String) -> Result<(), String> {
        use std::io::Write;
        if text.len() > 65536 {
            return Err("record exceeds 64KiB".into());
        }
        self.bytes = self
            .bytes
            .checked_add(text.len() + 1)
            .ok_or("output accounting overflow")?;
        if self.bytes > EVIDENCE_LIMIT || text.capacity() + 262144 > SCOPED_LIMIT {
            return Err("evidence/scoped capacity".into());
        }
        self.output
            .write_all(text.as_bytes())
            .and_then(|()| self.output.write_all(b"\n"))
            .and_then(|()| self.output.flush())
            .map_err(|e| format!("evidence write/flush failed: {e}"))
    }
}
fn exact_fields(r: EquityResult) -> [u64; 7] {
    [
        r.wins(),
        r.losses(),
        r.ties(),
        r.total_boards(),
        r.hero_twice_numerator(),
        r.villain_twice_numerator(),
        2 * r.total_boards(),
    ]
}
fn check_result(r: EquityResult, self_reversing: bool) -> Result<(), String> {
    let [w, l, t, n, h, v, d] = exact_fields(r);
    if n != EXPECTED_BOARDS
        || w.checked_add(l).and_then(|s| s.checked_add(t)) != Some(n)
        || w.checked_mul(2).and_then(|s| s.checked_add(t)) != Some(h)
        || l.checked_mul(2).and_then(|s| s.checked_add(t)) != Some(v)
        || n.checked_mul(2) != Some(d)
        || h.checked_add(v) != Some(d)
    {
        return Err("independent complete-result invariant failure".into());
    }
    if self_reversing && (w != l || h != n || v != n) {
        return Err("self-reversal exact-half invariant failure".into());
    }
    Ok(())
}
fn summary(mut times: [f64; 6]) -> (f64, f64, f64, f64, f64) {
    times.sort_by(f64::total_cmp);
    let sum: f64 = times.iter().sum();
    (
        times[0],
        times[5],
        sum / 6.0,
        (times[2] + times[3]) / 2.0,
        sum,
    )
}
struct Experiment {
    evidence: Evidence,
    start: Instant,
    attempts: u64,
    reserved: u64,
    completed: u64,
    unknown_progress: u64,
}
impl Experiment {
    fn body_check(&self) -> Result<(), String> {
        if self.start.elapsed() >= Duration::from_secs(BODY_SECONDS) {
            Err("whole-body cooperative deadline".into())
        } else {
            Ok(())
        }
    }
    fn run(&mut self) -> Result<(), String> {
        let preparation = Instant::now();
        if cfg!(debug_assertions) {
            return Err("genuine B2 requires release; no calculation admitted".into());
        }
        let cancelled = AtomicBool::new(false);
        let mut timings = [[0.0f64; 6]; 2];
        let mut results = [[None; 2]; 6];
        let preparation_ns = preparation.elapsed().as_nanos();
        self.evidence.record(format!("B2_PREPARATION nanoseconds={preparation_ns} utc={:?} utc_is_observation_not_duration=true",std::time::SystemTime::now()))?;
        self.evidence.record(format!("B2_BEGIN run={RUN_ID} plan={PLAN_ID} baseline=752366b2f5c8f1ab654d55c546a4630e4c94d3af call_seconds={CALL_SECONDS} body_seconds={BODY_SECONDS} admission_seconds={ADMISSION_SECONDS} attempts_limit=12 boards_limit={} scoped_limit={SCOPED_LIMIT} evidence_limit={EVIDENCE_LIMIT} rss=unavailable cooperative=true parent_death_cleanup=false",12*EXPECTED_BOARDS))?;
        for (case, (tuple, key, orbit, self_reversing)) in CASES.into_iter().enumerate() {
            let setup = Instant::now();
            let hero = ids_combo([tuple[0], tuple[1]]);
            let villain = ids_combo([tuple[2], tuple[3]]);
            if !hero.compatible(villain) {
                return Err("frozen literal overlap".into());
            }
            self.evidence.record(format!(
                "B2_CASE_SETUP case=S{} nanoseconds={}",
                case + 1,
                setup.elapsed().as_nanos()
            ))?;
            let order = if case % 2 == 0 { [0, 1] } else { [1, 0] };
            for model in order {
                self.body_check()?;
                let remaining =
                    Duration::from_secs(BODY_SECONDS).saturating_sub(self.start.elapsed());
                if remaining < Duration::from_secs(ADMISSION_SECONDS) {
                    return Err(format!(
                        "admission denied remaining={remaining:?} required={ADMISSION_SECONDS}s"
                    ));
                }
                if self.attempts >= 12 || self.reserved > 11 * EXPECTED_BOARDS {
                    return Err("attempt/reservation capacity".into());
                }
                // Conservative reservation precedes writing admission. A failed write
                // can leave uncertainty, never permission to retry/refund/continue.
                self.attempts += 1;
                self.reserved += EXPECTED_BOARDS;
                let model_name = if model == 0 { "Reference" } else { "Candidate" };
                self.evidence.record(format!("B2_ADMIT run={RUN_ID} plan={PLAN_ID} ordinal={} case=S{} tuple={tuple:?} key={key} orbit={orbit} self_reversing={self_reversing} hero={:?} villain={:?} evaluator={model_name} reservation={EXPECTED_BOARDS} attempted={} reserved={} completed={} unknown_progress={} remaining={remaining:?} required={ADMISSION_SECONDS}s",self.attempts,case+1,hero.cards(),villain.cards(),self.attempts,self.reserved,self.completed,self.unknown_progress))?;
                // A slow flush must not turn an earlier admission observation into
                // permission to launch after the remaining-time rule has failed.
                self.body_check()?;
                let remaining =
                    Duration::from_secs(BODY_SECONDS).saturating_sub(self.start.elapsed());
                if remaining < Duration::from_secs(ADMISSION_SECONDS) {
                    return Err(format!(
                        "post-flush admission denied remaining={remaining:?} required={ADMISSION_SECONDS}s; reserved slot unexecuted"
                    ));
                }
                let ctl = EquityControl::new(
                    &cancelled,
                    Instant::now() + Duration::from_secs(CALL_SECONDS),
                );
                // One outer branch, no runtime selection/logging in the hot loop.
                let started = Instant::now();
                let body_start = started.duration_since(self.start).as_nanos();
                let result = std::panic::catch_unwind(|| {
                    if model == 0 {
                        reference_equity(hero, villain, &ctl)
                    } else {
                        exact_equity_with(hero, villain, &ctl, evaluate_seven_candidate)
                    }
                });
                let elapsed = started.elapsed();
                let body_end = self.start.elapsed().as_nanos();
                let result = match result {
                    Ok(Ok(r)) => {
                        self.completed += r.total_boards();
                        Ok(r)
                    }
                    Ok(Err(e)) => {
                        match &e {
                            EquityError::Cancelled { completed_boards }
                            | EquityError::DeadlineExceeded { completed_boards } => {
                                self.completed += completed_boards
                            }
                            _ => self.unknown_progress += 1,
                        }
                        Err(format!("typed_error={e:?}"))
                    }
                    Err(_) => {
                        self.unknown_progress += 1;
                        Err("calculation panicked; progress unavailable".into())
                    }
                };
                let fields = result.as_ref().ok().map(|r| exact_fields(*r));
                let throughput = result
                    .as_ref()
                    .ok()
                    .map(|r| r.total_boards() as f64 / elapsed.as_secs_f64());
                self.evidence.record(format!("B2_RETURN ordinal={} case=S{} evaluator={model_name} body_start_ns={body_start} body_end_ns={body_end} elapsed_ns={} result={result:?} fields_W_L_T_N_H2_V2_D={fields:?} boards_per_second={throughput:?} attempted={} reserved={} completed={} unknown_progress={} call_limit={CALL_SECONDS} body_limit={BODY_SECONDS}",self.attempts,case+1,elapsed.as_nanos(),self.attempts,self.reserved,self.completed,self.unknown_progress))?;
                let r = result?;
                self.body_check()?;
                check_result(r, self_reversing)?;
                let seconds = elapsed.as_secs_f64();
                if !seconds.is_finite() || seconds <= 0.0 {
                    return Err("invalid calculation clock".into());
                }
                timings[model][case] = seconds;
                results[case][model] = Some(r);
            }
            let comparison = Instant::now();
            let reference = results[case][0].ok_or("missing reference result")?;
            let candidate = results[case][1].ok_or("missing candidate result")?;
            let a = exact_fields(reference);
            let b = exact_fields(candidate);
            for field in 0..7 {
                if a[field] != b[field] {
                    return Err(format!(
                        "pair mismatch S{} field={field} reference={a:?} candidate={b:?}",
                        case + 1
                    ));
                }
            }
            if reference != candidate {
                return Err("full EquityResult mismatch".into());
            }
            self.evidence.record(format!(
                "B2_PAIR case=S{} exact_checks=8 fields={a:?} equality=true comparison_ns={} speedup={} reduction_percent={}",
                case + 1,
                comparison.elapsed().as_nanos(),
                timings[0][case]/timings[1][case],
                100.0*(1.0-timings[1][case]/timings[0][case])
            ))?;
        }
        if (
            self.attempts,
            self.reserved,
            self.completed,
            self.unknown_progress,
        ) != (12, 12 * EXPECTED_BOARDS, 12 * EXPECTED_BOARDS, 0)
        {
            return Err("final consumption invariant".into());
        }
        let reporting = Instant::now();
        let r = summary(timings[0]);
        let c = summary(timings[1]);
        let ratios = std::array::from_fn(|i| timings[0][i] / timings[1][i]);
        let paired = summary(ratios);
        let aggregate = r.4 / c.4;
        self.evidence.record(format!(
            "B2_RATIO_RANGE minimum={} maximum={}",
            paired.0, paired.1
        ))?;
        self.evidence.record(format!("B2_STATS samples_reference={:?} samples_candidate={:?} tuple_order=min_max_mean_median_sum reference={r:?} candidate={c:?} ratios={ratios:?} median_paired={} ratio_of_medians={} aggregate={} target=2 target_achieved={} reference_boards_per_second={} candidate_boards_per_second={} any_candidate_slowdown={} pair_checks=48 independent_results=12",timings[0],timings[1],paired.3,r.3/c.3,aggregate,aggregate>=2.0,6.0*EXPECTED_BOARDS as f64/r.4,6.0*EXPECTED_BOARDS as f64/c.4,ratios.iter().any(|&x|x<1.0)))?;
        for (label, t) in [
            ("min", c.0),
            ("mean", c.2),
            ("median", c.3),
            ("max", c.1),
            ("assumed_1.5_max", 1.5 * c.1),
        ] {
            let seconds = 47008.0 * t;
            self.evidence.record(format!("B2_PROJECTION basis={label} seconds={seconds} hours={} continuous_days={} persistence_recovery_coordination=unknown not_a_bound=true",seconds/3600.0,seconds/86400.0))?;
            for workers in [2, 4, 8, 16] {
                for eta in [0.5, 0.75, 0.9] {
                    self.evidence.record(format!("B2_HYPOTHETICAL basis={label} workers={workers} efficiency={eta} seconds={} measured_scaling=false",seconds/(f64::from(workers)*eta)))?;
                }
            }
        }
        self.body_check()?;
        let body = self.start.elapsed().as_secs_f64();
        self.evidence.record(format!("B2_REPORTING nanoseconds={} scope=final_statistics_and_projection_including_flushes final_footer_excluded=true",reporting.elapsed().as_nanos()))?;
        self.evidence.record(format!("B2_COMPLETE mathematical_agreement=true execution_valid=provisional_until_final_body_check_and_test_exit performance_target_achieved={} body_seconds={body} calculation_seconds={} non_calculation_remainder_seconds={} attempted={} reserved={} completed={} unknown_progress=0 evidence_bytes_before_final={} scoped_margin_bytes=262144 rss=unavailable adoption=not_authorized",aggregate>=2.0,r.4+c.4,body-r.4-c.4,self.attempts,self.reserved,self.completed,self.evidence.bytes))?;
        self.body_check()
    }
}

#[test]
#[ignore = "B2 genuine twelve-call experiment: separate concrete Gate3 owner approval required"]
fn complete_matchup_release() {
    let mut experiment = Experiment {
        evidence: Evidence {
            output: std::io::stdout(),
            bytes: 0,
        },
        start: Instant::now(),
        attempts: 0,
        reserved: 0,
        completed: 0,
        unknown_progress: 0,
    };
    if let Err(error) = experiment.run() {
        // Best effort only after a broken writer. Never admit another calculation.
        let _=experiment.evidence.record(format!("B2_FAILED run={RUN_ID} error={error:?} attempted={} reserved={} completed={} unknown_progress={} unadmitted_slots={} conservative_charge={} body_seconds={}",experiment.attempts,experiment.reserved,experiment.completed,experiment.unknown_progress,12-experiment.attempts,experiment.reserved,experiment.start.elapsed().as_secs_f64()));
        panic!("B2 failed/incomplete; no retry authorized: {error}");
    }
}
