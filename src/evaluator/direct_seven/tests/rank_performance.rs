//! One separately authorized experiment; never part of ordinary execution.
use super::{
    Card, EvalError, HandCategory, HandRank, Run, SPACE, evaluate_best, evaluate_seven, pascal,
    unrank,
};
use sha2::{Digest, Sha256};
use std::fmt::{self, Write as FmtWrite};
use std::hint::black_box;
use std::io::Write as IoWrite;
use std::mem::{size_of, size_of_val};
use std::time::{Duration, Instant};

const HANDS: usize = 4096;
const OUTPUT_LIMIT: usize = 1024 * 1024;
const DATA_LIMIT: usize = 32 * 1024 * 1024;
const BODY_LIMIT: Duration = Duration::from_secs(120);
const LABELS: [&str; 8] = ["R0", "C0", "R1", "C1", "C2", "R2", "R3", "C3"];
const CORPUS_DOMAIN: &[u8] = b"TheStudy/PE6.4/P2.5-B1/corpus/v1\0";
const RANK_DOMAIN: &[u8] = b"TheStudy/PE6.4/P2.5-B1/ranks/v1\0";
type Evaluator = fn([Card; 7]) -> Result<HandRank, EvalError>;

#[derive(Clone, Copy, Default, Debug)]
struct Pass {
    admitted: bool,
    attempted: usize,
    returned: usize,
    completed: usize,
    elapsed: Option<Duration>,
}

struct Report {
    text: String,
    elapsed: Duration,
}
impl fmt::Write for Report {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        // Leave room for the bounded runtime/harness failure messages.
        if self.text.len() + text.len() > OUTPUT_LIMIT - 4096 {
            return Err(fmt::Error);
        }
        self.text.push_str(text);
        Ok(())
    }
}
impl Report {
    fn emit(&mut self, args: fmt::Arguments<'_>) {
        let started = Instant::now();
        let previous = self.text.len();
        self.write_fmt(args).expect("B1 bounded diagnostic output");
        self.write_char('\n').expect("B1 bounded diagnostic output");
        print!("{}", &self.text[previous..]);
        std::io::stdout().flush().expect("B1 diagnostic write");
        self.elapsed += started.elapsed();
    }
}

struct Experiment {
    start: Instant,
    phase: &'static str,
    active: Option<usize>,
    active_start: Option<Instant>,
    passes: [Pass; 8],
    comparisons: usize,
    category_checks: usize,
    component_checks: usize,
    digest_checks: usize,
    sha_operations: usize,
    hash_bytes: usize,
    scoped_bytes: usize,
    verification: Duration,
    report: Report,
    finished: bool,
}
impl Experiment {
    fn new() -> Self {
        Self {
            start: Instant::now(),
            phase: "setup",
            active: None,
            active_start: None,
            passes: [Pass::default(); 8],
            comparisons: 0,
            category_checks: 0,
            component_checks: 0,
            digest_checks: 0,
            sha_operations: 0,
            hash_bytes: 0,
            scoped_bytes: 0,
            verification: Duration::ZERO,
            report: Report {
                text: String::with_capacity(OUTPUT_LIMIT),
                elapsed: Duration::ZERO,
            },
            finished: false,
        }
    }
    fn guard(&self) {
        assert!(
            self.start.elapsed() <= BODY_LIMIT,
            "B1 body deadline: actual={:?} limit={BODY_LIMIT:?} phase={}",
            self.start.elapsed(),
            self.phase
        );
    }
    fn hash_start(&mut self) -> Sha256 {
        self.guard();
        self.sha_operations += 1;
        assert!(self.sha_operations <= 9, "B1 runtime SHA operation cap");
        Sha256::new()
    }
    fn hash_update(&mut self, hash: &mut Sha256, bytes: &[u8]) {
        self.hash_bytes += bytes.len();
        assert!(self.hash_bytes <= 256 * 1024, "B1 runtime hash byte cap");
        hash.update(bytes);
    }
    fn counts(&self, reference: bool) -> (usize, usize, usize, usize) {
        self.passes
            .iter()
            .enumerate()
            .filter(|(i, _)| is_reference(*i) == reference)
            .fold(
                (0, 0, 0, 0),
                |(reserved, attempted, returned, completed), (_, p)| {
                    (
                        reserved + usize::from(p.admitted) * HANDS,
                        attempted + p.attempted,
                        returned + p.returned,
                        completed + p.completed,
                    )
                },
            )
    }
    fn memory(
        &mut self,
        hands: &Vec<[Card; 7]>,
        ids: &Vec<[u8; 7]>,
        outputs: &[Vec<Option<HandRank>>; 8],
    ) {
        self.scoped_bytes = hands.capacity() * size_of::<[Card; 7]>()
            + ids.capacity() * size_of::<[u8; 7]>()
            + outputs
                .iter()
                .map(|v| v.capacity() * size_of::<Option<HandRank>>())
                .sum::<usize>()
            + self.report.text.capacity()
            + size_of_val(outputs)
            + size_of_val(hands)
            + size_of_val(ids)
            + size_of::<Self>()
            + size_of::<Run>()
            + size_of::<[[u64; 8]; 53]>()
            + 8192;
        assert!(
            self.scoped_bytes <= DATA_LIMIT,
            "B1 scoped capacity/data guard"
        );
    }
}
impl Drop for Experiment {
    fn drop(&mut self) {
        if !self.finished {
            let r = self.counts(true);
            let c = self.counts(false);
            self.report.emit(format_args!(
                "B1 FAILED/INCOMPLETE phase={} active={:?} active_partial_elapsed={:?} R_reserved/attempted/returned/completed={r:?} C_reserved/attempted/returned/completed={c:?} reference_five_charge={} comparisons={} SHA_ops={} hash_bytes={} elapsed={:?}; no retry; unavailable values are not zero",
                self.phase, self.active.map(|i| LABELS[i]),
                self.active_start.map(|t| t.elapsed()), r.1 * 21,
                self.comparisons, self.sha_operations, self.hash_bytes, self.start.elapsed()
            ));
        }
    }
}
fn is_reference(pass: usize) -> bool {
    matches!(pass, 0 | 2 | 5 | 6)
}
fn reference(cards: [Card; 7]) -> Result<HandRank, EvalError> {
    evaluate_best(&cards)
}

/// Identical loop, dispatch, error branch and retained-output work for both paths.
/// No clocks, hashes, diagnostics, corpus construction or rank comparisons here.
#[inline(never)]
fn timed_loop(
    evaluator: Evaluator,
    hands: &[[Card; 7]],
    output: &mut [Option<HandRank>],
    progress: &mut Pass,
) -> Result<(), (usize, EvalError)> {
    for (index, (cards, slot)) in hands.iter().zip(output).enumerate() {
        progress.attempted += 1;
        let result = black_box(evaluator(black_box(*cards)));
        progress.returned += 1;
        match result {
            Ok(rank) => {
                *slot = Some(rank);
                progress.completed += 1;
            }
            Err(error) => return Err((index, error)),
        }
    }
    Ok(())
}

fn perform(
    exp: &mut Experiment,
    pass: usize,
    hands: &[[Card; 7]],
    output: &mut [Option<HandRank>],
) {
    exp.guard();
    exp.phase = "rank pass";
    assert_eq!(hands.len(), HANDS);
    assert_eq!(output.len(), HANDS);
    assert!(!exp.passes[pass].admitted, "duplicate pass admission");
    let reference_path = is_reference(pass);
    assert!(
        exp.counts(reference_path).0 + HANDS <= 16_384,
        "B1 admitted call cap"
    );
    exp.passes[pass].admitted = true;
    exp.active = Some(pass);
    let evaluator: Evaluator = if reference_path {
        reference
    } else {
        evaluate_seven
    };
    let evaluator = black_box(evaluator);
    let started = Instant::now();
    exp.active_start = Some(started);
    let result = timed_loop(evaluator, hands, output, &mut exp.passes[pass]);
    let elapsed = started.elapsed();
    exp.passes[pass].elapsed = Some(elapsed);
    let p = exp.passes[pass];
    exp.report.emit(format_args!(
        "B1 pass={} kind={} elapsed_ns={} attempted={} returned={} completed={} eval_per_s={:.9}",
        LABELS[pass],
        if pass < 2 { "warmup" } else { "measured" },
        elapsed.as_nanos(),
        p.attempted,
        p.returned,
        p.completed,
        p.completed as f64 / elapsed.as_secs_f64()
    ));
    if let Err((index, error)) = result {
        panic!(
            "B1 unexpected EvalError pass={} index={index} cards={:?} error={error:?}",
            LABELS[pass],
            hands[index].map(Card::id)
        );
    }
    assert!(
        elapsed > Duration::ZERO && elapsed.as_secs_f64().is_finite(),
        "B1 invalid duration"
    );
    assert_eq!(p.completed, HANDS);
    exp.active = None;
    exp.active_start = None;
    exp.guard();
}

fn category_byte(category: HandCategory) -> u8 {
    match category {
        HandCategory::HighCard => 0,
        HandCategory::OnePair => 1,
        HandCategory::TwoPair => 2,
        HandCategory::ThreeOfAKind => 3,
        HandCategory::Straight => 4,
        HandCategory::Flush => 5,
        HandCategory::FullHouse => 6,
        HandCategory::FourOfAKind => 7,
        HandCategory::StraightFlush => 8,
    }
}
fn hex(bytes: [u8; 32]) -> String {
    let mut text = String::with_capacity(64);
    for byte in bytes {
        write!(&mut text, "{byte:02x}").unwrap();
    }
    text
}
fn corpus_digest(exp: &mut Experiment, hands: &[[Card; 7]]) -> [u8; 32] {
    let mut hash = exp.hash_start();
    exp.hash_update(&mut hash, CORPUS_DOMAIN);
    exp.hash_update(&mut hash, &(HANDS as u32).to_le_bytes());
    for (i, cards) in hands.iter().enumerate() {
        if i % 256 == 0 {
            exp.guard();
        }
        exp.hash_update(&mut hash, &cards.map(Card::id));
    }
    hash.finalize().into()
}
fn rank_digest(exp: &mut Experiment, output: &[Option<HandRank>], corpus: [u8; 32]) -> [u8; 32] {
    let mut hash = exp.hash_start();
    exp.hash_update(&mut hash, RANK_DOMAIN);
    exp.hash_update(&mut hash, &(HANDS as u32).to_le_bytes());
    exp.hash_update(&mut hash, &corpus);
    for (i, rank) in output.iter().enumerate() {
        if i % 256 == 0 {
            exp.guard();
        }
        let rank = rank.expect("B1 checksum requires populated slot");
        let [a, b, c, d, e] = rank.tiebreak;
        exp.hash_update(&mut hash, &[category_byte(rank.category), a, b, c, d, e]);
    }
    hash.finalize().into()
}
fn edge(
    exp: &mut Experiment,
    hands: &[[Card; 7]],
    outputs: &[Vec<Option<HandRank>>; 8],
    left: usize,
    right: usize,
) {
    for (i, cards) in hands.iter().enumerate() {
        if i % 256 == 0 {
            exp.guard();
        }
        let a = outputs[left][i].expect("B1 comparison requires populated left slot");
        let b = outputs[right][i].expect("B1 comparison requires populated right slot");
        exp.category_checks += 1;
        let mut same = a.category == b.category;
        for k in 0..5 {
            exp.component_checks += 1;
            same &= a.tiebreak[k] == b.tiebreak[k];
        }
        exp.comparisons += 1;
        if !(a == b && same) {
            panic!(
                "B1 mismatch {} vs {} index={i} IDs={:?} cards={:?} left={a:?} right={b:?}",
                LABELS[left],
                LABELS[right],
                cards.map(Card::id),
                cards.map(|c| c.to_string())
            );
        }
    }
}

fn verify_pair(
    exp: &mut Experiment,
    pair: (usize, usize),
    hands: &[[Card; 7]],
    outputs: &[Vec<Option<HandRank>>; 8],
    corpus: [u8; 32],
    digests: &mut [Option<[u8; 32]>; 8],
) {
    exp.phase = "verification/hash";
    exp.guard();
    let started = Instant::now();
    let (r, c) = pair;
    edge(exp, hands, outputs, r, c);
    if r != 0 {
        edge(exp, hands, outputs, r, 0);
        edge(exp, hands, outputs, c, 1);
    }
    for p in [r, c] {
        let digest = rank_digest(exp, &outputs[p], corpus);
        if p != 0 {
            exp.digest_checks += 1;
            assert_eq!(Some(digest), digests[0], "B1 rank digest disagreement");
        }
        digests[p] = Some(digest);
        exp.report.emit(format_args!(
            "B1 verified_output={} SHA256={}",
            LABELS[p],
            hex(digest)
        ));
    }
    exp.verification += started.elapsed();
    exp.guard();
}

fn stats(exp: &mut Experiment) {
    let elapsed = |i: usize| exp.passes[i].elapsed.unwrap().as_secs_f64();
    let r = [elapsed(2), elapsed(5), elapsed(6)];
    let c = [elapsed(3), elapsed(4), elapsed(7)];
    let mut rs = r;
    let mut cs = c;
    rs.sort_by(f64::total_cmp);
    cs.sort_by(f64::total_cmp);
    let speedup = rs[1] / cs[1];
    exp.report.emit(format_args!(
        "B1 statistics R_min/median/max_s={:.12}/{:.12}/{:.12} C_min/median/max_s={:.12}/{:.12}/{:.12} R_median_eval_per_s={:.9} C_median_eval_per_s={:.9} R_median_ns_per_hand={:.9} C_median_ns_per_hand={:.9} median_duration_ratio={:.9} relative_duration_reduction={:.12} target_2x_achieved={}",
        rs[0],rs[1],rs[2],cs[0],cs[1],cs[2],HANDS as f64/rs[1],HANDS as f64/cs[1],
        rs[1]*1e9/HANDS as f64,cs[1]*1e9/HANDS as f64,speedup,1.0-cs[1]/rs[1],speedup>=2.0
    ));
    for j in 0..3 {
        exp.report.emit(format_args!(
            "B1 pair={} speedup={:.9} R_ns_per_hand={:.9} C_ns_per_hand={:.9}",
            j + 1,
            r[j] / c[j],
            r[j] * 1e9 / HANDS as f64,
            c[j] * 1e9 / HANDS as f64
        ));
    }
    exp.report.emit(format_args!(
        "B1 descriptive_variation R_range_over_median={:.9} C_range_over_median={:.9}; three passes, no statistical significance/sustained throughput claim",
        (rs[2]-rs[0])/rs[1],(cs[2]-cs[0])/cs[1]
    ));
}

#[test]
#[ignore = "Separately authorized P2.5-B1 release rank-only performance experiment"]
fn rank_only_release() {
    if cfg!(debug_assertions) {
        panic!("B1 requires release mode; no corpus/evaluator work in debug");
    }
    let mut exp = Experiment::new();
    let setup = Instant::now();
    exp.phase = "corpus/allocation";
    let mut construction = Run::new();
    construction.phase("B1 construction", 120);
    let table = pascal();
    assert_eq!(table[52][7], SPACE);
    let mut hands = Vec::with_capacity(HANDS);
    let mut ids = Vec::with_capacity(HANDS);
    let mut outputs: [Vec<Option<HandRank>>; 8] = std::array::from_fn(|_| vec![None; HANDS]);
    exp.memory(&hands, &ids, &outputs);
    for i in 0..HANDS {
        if i % 256 == 0 {
            exp.guard();
        }
        construction.context("B1 combinadic", i, 0, &[]);
        let cards = unrank(&mut construction, &table, (17 + 104_729 * i as u64) % SPACE);
        construction.legal(&cards);
        ids.push(cards.map(Card::id));
        hands.push(cards);
    }
    ids.sort_unstable();
    assert!(ids.windows(2).all(|p| p[0] != p[1]), "B1 duplicate corpus");
    assert_eq!(ids.len(), HANDS);
    assert_eq!(hands.len(), HANDS);
    assert!(construction.coefficient_inspections <= 1_490_944);
    assert_eq!(construction.reference_calls, 0);
    assert_eq!(construction.candidate_calls, 0);
    let digest = corpus_digest(&mut exp, &hands);
    let construction_elapsed = setup.elapsed();
    exp.report.emit(format_args!(
        "B1 corpus version=1 count={} SHA256={} first={:?} last={:?} coefficient_inspections={} setup_ns={} scoped_data_capacity_bytes={} rank_size={} output_slot_size={} release=true; no environment/profile changes",
        HANDS,hex(digest),hands[0].map(Card::id),hands[HANDS-1].map(Card::id),
        construction.coefficient_inspections,construction_elapsed.as_nanos(),exp.scoped_bytes,
        size_of::<HandRank>(),size_of::<Option<HandRank>>()
    ));
    let mut digests = [None; 8];
    for p in [0, 1, 2, 3, 4, 5, 6, 7] {
        perform(&mut exp, p, &hands, &mut outputs[p]);
        match p {
            1 => verify_pair(&mut exp, (0, 1), &hands, &outputs, digest, &mut digests),
            3 => verify_pair(&mut exp, (2, 3), &hands, &outputs, digest, &mut digests),
            5 => verify_pair(&mut exp, (5, 4), &hands, &outputs, digest, &mut digests),
            7 => verify_pair(&mut exp, (6, 7), &hands, &outputs, digest, &mut digests),
            _ => {}
        }
    }
    assert_eq!(exp.counts(true), (16_384, 16_384, 16_384, 16_384));
    assert_eq!(exp.counts(false), (16_384, 16_384, 16_384, 16_384));
    assert_eq!(exp.comparisons, 40_960);
    assert_eq!(exp.category_checks, 40_960);
    assert_eq!(exp.component_checks, 204_800);
    assert_eq!(exp.digest_checks, 7);
    assert_eq!(exp.sha_operations, 9);
    exp.phase = "reporting";
    stats(&mut exp);
    exp.report.emit(format_args!(
        "B1 verification_ns={} reporting_ns_before_this_record={} exact_rank_comparisons={} category_checks={} component_checks={} SHA_ops={} hash_input_bytes={} diagnostic_bytes_before_this_record={}",
        exp.verification.as_nanos(),exp.report.elapsed.as_nanos(),exp.comparisons,
        exp.category_checks,exp.component_checks,exp.sha_operations,exp.hash_bytes,exp.report.text.len()
    ));
    exp.guard();
    let body = exp.start.elapsed();
    exp.report.emit(format_args!(
        "B1 COMPLETE execution_valid=true exact_agreement=true reference_attempted/returned/completed=16384/16384/16384 candidate_attempted/returned/completed=16384/16384/16384 reference_five_charge=344064 genuine_invocations=0 genuine_boards=0 body_elapsed_ns={} limit_ns={} final_receipt_IO_excluded=true; no rerun, no production activation, no B2",
        body.as_nanos(),BODY_LIMIT.as_nanos()
    ));
    exp.finished = true;
}
