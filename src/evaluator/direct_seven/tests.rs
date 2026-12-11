use super::*;
use crate::evaluator::evaluate_best;
use std::cell::Cell;
use std::fmt::Debug;
use std::mem::{size_of, size_of_val};
use std::time::{Duration, Instant};

mod independent;
mod rank_performance;

type Fixture = (&'static str, HandCategory, [u8; 5]);
const CORPUS: usize = 65_536;
const SAVED: usize = 1_024;
const SPACE: u64 = 133_784_560;
const MEMORY_LIMIT: usize = 32 * 1024 * 1024;

const F_FIXTURES: [Fixture; 16] = [
    (
        "As Ks Qs Js Ts",
        HandCategory::StraightFlush,
        [14, 0, 0, 0, 0],
    ),
    (
        "As 2s 3s 4s 5s",
        HandCategory::StraightFlush,
        [5, 0, 0, 0, 0],
    ),
    (
        "9h Th Jh Qh Kh",
        HandCategory::StraightFlush,
        [13, 0, 0, 0, 0],
    ),
    (
        "Ac Ad Ah As Kd",
        HandCategory::FourOfAKind,
        [14, 13, 0, 0, 0],
    ),
    (
        "2c 2d 2h 2s Ac",
        HandCategory::FourOfAKind,
        [2, 14, 0, 0, 0],
    ),
    ("Ac Ad Ah Kc Kd", HandCategory::FullHouse, [14, 13, 0, 0, 0]),
    ("2c 2d 2h Ac Ad", HandCategory::FullHouse, [2, 14, 0, 0, 0]),
    ("Ah Jh 9h 5h 2h", HandCategory::Flush, [14, 11, 9, 5, 2]),
    ("As 2c 3d 4h 5s", HandCategory::Straight, [5, 0, 0, 0, 0]),
    ("Ts Jc Qd Kh As", HandCategory::Straight, [14, 0, 0, 0, 0]),
    (
        "Qc Qd Qh As Kd",
        HandCategory::ThreeOfAKind,
        [12, 14, 13, 0, 0],
    ),
    ("Ac Ad Kc Kd 2s", HandCategory::TwoPair, [14, 13, 2, 0, 0]),
    ("2c 2d 3c 3d As", HandCategory::TwoPair, [3, 2, 14, 0, 0]),
    ("Ac Ad Kc Qd 2s", HandCategory::OnePair, [14, 13, 12, 2, 0]),
    ("2c 2d As Kh Qc", HandCategory::OnePair, [2, 14, 13, 12, 0]),
    ("Ac Kd 9h 6s 2c", HandCategory::HighCard, [14, 13, 9, 6, 2]),
];

const X_FIXTURES: [Fixture; 16] = [
    (
        "As Ks Qs Js Ts 2c",
        HandCategory::StraightFlush,
        [14, 0, 0, 0, 0],
    ),
    (
        "As 2s 3s 4s 5s 6s",
        HandCategory::StraightFlush,
        [6, 0, 0, 0, 0],
    ),
    (
        "Ac Ad Ah As Qc Kd",
        HandCategory::FourOfAKind,
        [14, 13, 0, 0, 0],
    ),
    (
        "Kc Kd Kh Ks 2c Ac",
        HandCategory::FourOfAKind,
        [13, 14, 0, 0, 0],
    ),
    (
        "Ac Ad Ah Kc Kd Kh",
        HandCategory::FullHouse,
        [14, 13, 0, 0, 0],
    ),
    (
        "Qc Qd Qh 2c 2d As",
        HandCategory::FullHouse,
        [12, 2, 0, 0, 0],
    ),
    ("Ah Kh Jh 9h 5h 2h", HandCategory::Flush, [14, 13, 11, 9, 5]),
    (
        "9c Tc Jc Qc Kc Ac",
        HandCategory::StraightFlush,
        [14, 0, 0, 0, 0],
    ),
    ("As 2c 3d 4h 5s 6c", HandCategory::Straight, [6, 0, 0, 0, 0]),
    (
        "9c Td Jh Qs Kc Ad",
        HandCategory::Straight,
        [14, 0, 0, 0, 0],
    ),
    (
        "Qc Qd Qh As Kd 2c",
        HandCategory::ThreeOfAKind,
        [12, 14, 13, 0, 0],
    ),
    (
        "Ac Ad Kc Kd Qc Qd",
        HandCategory::TwoPair,
        [14, 13, 12, 0, 0],
    ),
    (
        "Ac Ad Kc Kd Qs 2c",
        HandCategory::TwoPair,
        [14, 13, 12, 0, 0],
    ),
    (
        "2c 2d As Kh Qc 9s",
        HandCategory::OnePair,
        [2, 14, 13, 12, 0],
    ),
    (
        "Ac Kd Qh 9s 6c 2d",
        HandCategory::HighCard,
        [14, 13, 12, 9, 6],
    ),
    ("Ah 2h 3h 4h 9h 5c", HandCategory::Flush, [14, 9, 4, 3, 2]),
];

const Y_FIXTURES: [Fixture; 32] = [
    (
        "As Ks Qs Js Ts 2c 3d",
        HandCategory::StraightFlush,
        [14, 0, 0, 0, 0],
    ),
    (
        "As 2s 3s 4s 5s 6s 7s",
        HandCategory::StraightFlush,
        [7, 0, 0, 0, 0],
    ),
    (
        "Ac Ad Ah As 2c Qc Kd",
        HandCategory::FourOfAKind,
        [14, 13, 0, 0, 0],
    ),
    (
        "2c 2d 2h 2s Ac Ad Kh",
        HandCategory::FourOfAKind,
        [2, 14, 0, 0, 0],
    ),
    (
        "Ac Ad Ah Kc Kd Kh 2s",
        HandCategory::FullHouse,
        [14, 13, 0, 0, 0],
    ),
    (
        "Qc Qd Qh Ac Ad Kc Kd",
        HandCategory::FullHouse,
        [12, 14, 0, 0, 0],
    ),
    (
        "Ah Kh Jh 9h 5h 3h 2h",
        HandCategory::Flush,
        [14, 13, 11, 9, 5],
    ),
    (
        "Ah 2h 3h 4h 9h 5c Kd",
        HandCategory::Flush,
        [14, 9, 4, 3, 2],
    ),
    (
        "2c 3d 4h 5s 6c 7d 8h",
        HandCategory::Straight,
        [8, 0, 0, 0, 0],
    ),
    (
        "As 2c 3d 4h 5s Kd Qc",
        HandCategory::Straight,
        [5, 0, 0, 0, 0],
    ),
    (
        "Qc Qd Qh As Kd 9c 2s",
        HandCategory::ThreeOfAKind,
        [12, 14, 13, 0, 0],
    ),
    (
        "Ac Ad Kc Kd Qc Qd 2s",
        HandCategory::TwoPair,
        [14, 13, 12, 0, 0],
    ),
    (
        "2c 2d 3c 3d Ac Kh 9s",
        HandCategory::TwoPair,
        [3, 2, 14, 0, 0],
    ),
    (
        "Ac Ad Kc Qd 9h 4s 2c",
        HandCategory::OnePair,
        [14, 13, 12, 9, 0],
    ),
    (
        "Ac Kd Qh 9s 6c 3d 2h",
        HandCategory::HighCard,
        [14, 13, 12, 9, 6],
    ),
    (
        "9h Th Jh Qh Kh Ac 2d",
        HandCategory::StraightFlush,
        [13, 0, 0, 0, 0],
    ),
    (
        "Kc Qd Jh 9s 6c 4d 2h",
        HandCategory::HighCard,
        [13, 12, 11, 9, 6],
    ),
    (
        "Ac Qd Jh 9s 6c 4d 2h",
        HandCategory::HighCard,
        [14, 12, 11, 9, 6],
    ),
    (
        "Ac Kd Jh 9s 6c 4d 2h",
        HandCategory::HighCard,
        [14, 13, 11, 9, 6],
    ),
    (
        "Ac Kd Qh 8s 6c 4d 2h",
        HandCategory::HighCard,
        [14, 13, 12, 8, 6],
    ),
    (
        "Ac Kd Qh 9s 5c 4d 2h",
        HandCategory::HighCard,
        [14, 13, 12, 9, 5],
    ),
    (
        "Kh Qh Jh 9h 5h 3c 2d",
        HandCategory::Flush,
        [13, 12, 11, 9, 5],
    ),
    (
        "Ah Qh Jh 9h 5h 3c 2d",
        HandCategory::Flush,
        [14, 12, 11, 9, 5],
    ),
    (
        "Ah Kh Th 9h 5h 3c 2d",
        HandCategory::Flush,
        [14, 13, 10, 9, 5],
    ),
    (
        "Ah Kh Jh 8h 5h 3c 2d",
        HandCategory::Flush,
        [14, 13, 11, 8, 5],
    ),
    (
        "Ah Kh Jh 9h 4h 3c 2d",
        HandCategory::Flush,
        [14, 13, 11, 9, 4],
    ),
    (
        "Ac Ad Qc Jd 9h 4s 2c",
        HandCategory::OnePair,
        [14, 12, 11, 9, 0],
    ),
    (
        "Ac Ad Kc Jd 9h 4s 2c",
        HandCategory::OnePair,
        [14, 13, 11, 9, 0],
    ),
    (
        "Ac Ad Kc Qd 8h 4s 2c",
        HandCategory::OnePair,
        [14, 13, 12, 8, 0],
    ),
    (
        "Qc Qd Qh As Jd 9c 2s",
        HandCategory::ThreeOfAKind,
        [12, 14, 11, 0, 0],
    ),
    (
        "Ac Ad Qc Qd Kc Jd 2s",
        HandCategory::TwoPair,
        [14, 12, 13, 0, 0],
    ),
    (
        "Ac Ad Kc Kd Jc Td 2s",
        HandCategory::TwoPair,
        [14, 13, 11, 0, 0],
    ),
];

struct Run {
    start: Instant,
    phase_start: Instant,
    phase: &'static str,
    limit: Duration,
    corpus: &'static str,
    index: usize,
    transformation: usize,
    cards: [u8; 7],
    width: usize,
    reference_calls: u64,
    reference_returns: u64,
    reference_five: u64,
    candidate_calls: u64,
    candidate_returns: u64,
    golden_cases: u64,
    differential_cases: u64,
    metamorphic_cases: u64,
    subspace_cases: u64,
    coefficient_inspections: u64,
    memory_peak: usize,
    reported: Cell<bool>,
}

impl Run {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            start: now,
            phase_start: now,
            phase: "goldens",
            limit: Duration::from_secs(30),
            corpus: "Y",
            index: 0,
            transformation: 0,
            cards: [0; 7],
            width: 0,
            reference_calls: 0,
            reference_returns: 0,
            reference_five: 0,
            candidate_calls: 0,
            candidate_returns: 0,
            golden_cases: 0,
            differential_cases: 0,
            metamorphic_cases: 0,
            subspace_cases: 0,
            coefficient_inspections: 0,
            memory_peak: 0,
            reported: Cell::new(false),
        }
    }

    fn context(
        &mut self,
        corpus: &'static str,
        index: usize,
        transformation: usize,
        cards: &[Card],
    ) {
        self.corpus = corpus;
        self.index = index;
        self.transformation = transformation;
        self.cards = [0; 7];
        self.width = cards.len();
        for (target, card) in self.cards.iter_mut().zip(cards) {
            *target = card.id();
        }
        self.check();
    }

    fn fail(&self, detail: impl std::fmt::Display) -> ! {
        self.reported.set(true);
        panic!(
            "P2.5-A FAIL version=1 phase={} corpus={} index={} transform={} cards={:?} detail={} reference_attempts/returns={}/{} candidate_attempts/returns={}/{} reference_five_charged={} completed_cases={}/{}/{}/{} phase_elapsed={:?} total_elapsed={:?}; STOP, no retry",
            self.phase,
            self.corpus,
            self.index,
            self.transformation,
            &self.cards[..self.width],
            detail,
            self.reference_calls,
            self.reference_returns,
            self.candidate_calls,
            self.candidate_returns,
            self.reference_five,
            self.golden_cases,
            self.differential_cases,
            self.metamorphic_cases,
            self.subspace_cases,
            self.phase_start.elapsed(),
            self.start.elapsed()
        );
    }

    fn require(&self, condition: bool, message: &'static str) {
        if !condition {
            self.fail(message);
        }
    }

    fn equal<T: PartialEq + Debug>(&self, actual: T, expected: T) {
        if actual != expected {
            self.fail(format_args!("actual={actual:?} expected={expected:?}"));
        }
    }

    fn check(&self) {
        self.require(
            self.start.elapsed() <= Duration::from_secs(300),
            "whole-pass 300s guard",
        );
        self.require(
            self.phase_start.elapsed() <= self.limit,
            "phase duration guard",
        );
    }

    fn phase(&mut self, name: &'static str, seconds: u64) {
        self.check();
        self.phase = name;
        self.phase_start = Instant::now();
        self.limit = Duration::from_secs(seconds);
    }

    fn legal(&self, cards: &[Card]) {
        let mut seen = 0_u64;
        for card in cards {
            self.require(
                card.id() < 52 && seen & card.mask() == 0,
                "illegal fixture identity",
            );
            seen |= card.mask();
        }
        self.equal(seen.count_ones() as usize, cards.len());
    }

    fn reference(&mut self, cards: &[Card], five: u64) -> Result<HandRank, EvalError> {
        self.check();
        self.reference_calls += 1;
        self.reference_five += five;
        let result = evaluate_best(cards);
        self.reference_returns += 1;
        self.check();
        result
    }

    fn candidate(&mut self, cards: [Card; 7]) -> Result<HandRank, EvalError> {
        self.check();
        self.candidate_calls += 1;
        let result = evaluate_seven(cards);
        self.candidate_returns += 1;
        self.check();
        result
    }

    fn compare(&mut self, cards: [Card; 7]) -> (HandRank, HandRank) {
        self.legal(&cards);
        let reference = self.reference(&cards, 21);
        let candidate = self.candidate(cards);
        self.equal(candidate, reference);
        match (reference, candidate) {
            (Ok(reference), Ok(candidate)) => (reference, candidate),
            _ => self.fail("legal hand unexpectedly rejected"),
        }
    }

    fn memory(&mut self, vector_bytes: usize) {
        let fixtures = size_of_val(&F_FIXTURES)
            + size_of_val(&X_FIXTURES)
            + size_of_val(&Y_FIXTURES)
            + F_FIXTURES
                .iter()
                .chain(&X_FIXTURES)
                .chain(&Y_FIXTURES)
                .map(|f| f.0.len())
                .sum::<usize>();
        // Scoped payload/capacity accounting, not allocator metadata or process RSS.
        let bytes =
            vector_bytes + fixtures + size_of::<Self>() + size_of::<[[u64; 8]; 53]>() + 4096;
        self.memory_peak = self.memory_peak.max(bytes);
        self.require(bytes <= MEMORY_LIMIT, "32MiB scoped data guard");
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        if std::thread::panicking() && !self.reported.get() {
            // Unexpected panics still retain attempted work and the current input.
            eprintln!(
                "P2.5-A unexpected panic phase={} corpus={} index={} transform={} cards={:?} reference_attempts/returns={}/{} candidate_attempts/returns={}/{} reference_five_charged={}; STOP",
                self.phase,
                self.corpus,
                self.index,
                self.transformation,
                &self.cards[..self.width],
                self.reference_calls,
                self.reference_returns,
                self.candidate_calls,
                self.candidate_returns,
                self.reference_five
            );
        }
    }
}

fn parse<const N: usize>(text: &str) -> [Card; N] {
    let mut words = text.split_whitespace();
    let cards = std::array::from_fn(|_| Card::parse(words.next().expect("literal width")).unwrap());
    assert!(words.next().is_none(), "literal width");
    cards
}

fn rotate(cards: &[Card], shift: u8) -> [Card; 7] {
    let mut changed = [Card::try_from_id(0).unwrap(); 7];
    for (target, card) in changed.iter_mut().zip(cards) {
        *target = Card::try_from_id(card.id() / 4 * 4 + (card.id() % 4 + shift) % 4).unwrap();
    }
    changed
}

fn golden_width<const N: usize>(
    run: &mut Run,
    name: &'static str,
    fixtures: &[Fixture],
    shifts: u8,
) -> [Option<HandRank>; 64] {
    let mut saved = [None; 64];
    for (index, &(text, category, tiebreak)) in fixtures.iter().enumerate() {
        let input = parse::<N>(text);
        let expected = HandRank { category, tiebreak };
        let mut original = None;
        for shift in 0..shifts {
            let changed = rotate(&input, shift);
            let cards = &changed[..N];
            run.context(name, index, usize::from(shift), cards);
            run.legal(cards);
            let reference = run.reference(
                cards,
                match N {
                    5 => 1,
                    6 => 6,
                    7 => 21,
                    _ => unreachable!(),
                },
            );
            run.equal(reference, Ok(expected));
            if N == 7 {
                let candidate = run.candidate(changed);
                run.equal(candidate, Ok(expected));
            }
            if let Some(prior) = original {
                run.equal(reference, prior);
            }
            original = Some(reference);
            saved[index * usize::from(shifts) + usize::from(shift)] = Some(expected);
            run.golden_cases += 1;
        }
    }
    saved
}

fn goldens(run: &mut Run) {
    let seven = golden_width::<7>(run, "Y", &Y_FIXTURES, 2);
    // Stored, already verified literal keys: no hidden evaluator calls.
    for (strong, weak) in [
        (0, 1),
        (2, 3),
        (4, 5),
        (6, 21),
        (6, 22),
        (6, 23),
        (6, 24),
        (6, 25),
        (14, 16),
        (14, 17),
        (14, 18),
        (14, 19),
        (14, 20),
        (13, 26),
        (13, 27),
        (13, 28),
        (10, 29),
        (11, 30),
        (11, 31),
    ] {
        run.require(
            seven[strong * 2] > seven[weak * 2],
            "stored golden ordering",
        );
    }
    golden_width::<5>(run, "F", &F_FIXTURES, 4);
    golden_width::<6>(run, "X", &X_FIXTURES, 4);

    let deck: [Card; 52] = std::array::from_fn(|id| Card::try_from_id(id as u8).unwrap());
    for n in (0..=4).chain(8..=34) {
        run.context("count", n, 0, &[]);
        let actual = run.reference(&deck[..n], 0);
        run.equal(actual, Err(EvalError::InvalidCardCount(n)));
        run.golden_cases += 1;
    }
    for (base_index, (base, limit)) in [
        (parse::<7>("2c 2d 2h 2s 3c 3d 3h"), 21),
        (parse::<7>("As 2c 3d 4h 5s Kd Qc"), 11),
    ]
    .into_iter()
    .enumerate()
    {
        let mut case = 0;
        'pairs: for i in 0..7 {
            for j in i + 1..7 {
                if case == limit {
                    break 'pairs;
                }
                let mut cards = base;
                cards[j] = cards[i];
                run.context("duplicate", case, base_index, &cards);
                let expected = Err(EvalError::DuplicateCard(base[i]));
                let reference = run.reference(&cards, 0);
                let candidate = run.candidate(cards);
                run.equal(reference, expected);
                run.equal(candidate, expected);
                run.golden_cases += 1;
                case += 1;
            }
        }
        run.equal(case, limit);
    }
    run.equal(run.golden_cases, 256);
}

fn pascal() -> [[u64; 8]; 53] {
    let mut table = [[0_u64; 8]; 53];
    for row in &mut table {
        row[0] = 1;
    }
    for n in 1..=52 {
        for k in 1..=7 {
            if k <= n {
                table[n][k] = table[n - 1][k - 1].checked_add(table[n - 1][k]).unwrap();
            }
        }
    }
    table
}

fn unrank(run: &mut Run, table: &[[u64; 8]; 53], x: u64) -> [Card; 7] {
    let mut remainder = x;
    let mut upper = 51;
    let mut ids = [0_u8; 7];
    let before = run.coefficient_inspections;
    for j in (1..=7).rev() {
        let mut selected = None;
        for c in (j - 1..=upper).rev() {
            run.coefficient_inspections += 1;
            if table[c][j] <= remainder {
                selected = Some(c);
                break;
            }
        }
        let c = selected.expect("combinadic rank in range");
        ids[j - 1] = c as u8;
        remainder -= table[c][j];
        if j > 1 {
            upper = c - 1;
        }
    }
    run.equal(remainder, 0);
    run.require(
        run.coefficient_inspections - before <= 364,
        "unranking inspection cap",
    );
    run.require(
        ids.windows(2).all(|p| p[0] < p[1]),
        "combinadic sorted identity",
    );
    let rank_back = ids
        .iter()
        .enumerate()
        .try_fold(0_u64, |sum, (j, &id)| {
            sum.checked_add(table[usize::from(id)][j + 1])
        })
        .unwrap();
    run.equal(rank_back, x);
    ids.map(|id| Card::try_from_id(id).unwrap())
}

#[derive(Clone, Copy)]
struct Baseline {
    cards: [Card; 7],
    reference: HandRank,
    candidate: HandRank,
}

fn corpus(run: &mut Run) -> Vec<[Card; 7]> {
    run.phase("construction", 30);
    let table = pascal();
    run.equal(table[52][7], SPACE);
    let mut hands = Vec::with_capacity(CORPUS);
    let mut identities = Vec::with_capacity(CORPUS);
    run.memory(
        hands.capacity() * size_of::<[Card; 7]>()
            + identities.capacity() * size_of::<[u8; 7]>()
            + SAVED * size_of::<Baseline>()
            + 3 * size_of::<Vec<u8>>(),
    );
    for i in 0..CORPUS {
        run.context("combinadic", i, 0, &[]);
        let x = (17 + 104_729 * i as u64) % SPACE;
        let hand = unrank(run, &table, x);
        run.legal(&hand);
        identities.push(hand.map(Card::id));
        hands.push(hand);
    }
    run.check();
    identities.sort_unstable();
    run.check();
    for pair in identities.windows(2) {
        run.require(pair[0] != pair[1], "duplicate corpus hand");
    }
    run.equal(hands.len(), CORPUS);
    run.equal(identities.len(), CORPUS);
    run.require(
        run.coefficient_inspections <= 23_855_104,
        "total coefficient inspection cap",
    );
    hands
}

fn differential(run: &mut Run, hands: &[[Card; 7]]) -> Vec<Baseline> {
    run.phase("differential", 120);
    let mut saved = Vec::with_capacity(SAVED);
    run.memory(
        size_of_val(hands) + saved.capacity() * size_of::<Baseline>() + 2 * size_of::<Vec<u8>>(),
    );
    for (i, &cards) in hands.iter().enumerate() {
        run.context("differential", i, 0, &cards);
        let (reference, candidate) = run.compare(cards);
        if i < SAVED {
            saved.push(Baseline {
                cards,
                reference,
                candidate,
            });
        }
        run.differential_cases += 1;
    }
    run.equal(saved.len(), SAVED);
    saved
}

fn suit_maps() -> [[u8; 4]; 24] {
    let mut maps = [[0; 4]; 24];
    let mut count = 0;
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    if a != b && a != c && a != d && b != c && b != d && c != d {
                        maps[count] = [a, b, c, d];
                        count += 1;
                    }
                }
            }
        }
    }
    assert_eq!(count, 24);
    maps
}

fn metamorphic(run: &mut Run, saved: &[Baseline]) {
    run.phase("metamorphic", 60);
    let maps = suit_maps();
    let permutations = [
        [6, 5, 4, 3, 2, 1, 0],
        [1, 2, 3, 4, 5, 6, 0],
        [1, 0, 2, 3, 4, 5, 6],
        [0, 2, 4, 6, 1, 3, 5],
    ];
    for (i, baseline) in saved.iter().enumerate() {
        for (map_index, map) in maps.iter().enumerate() {
            let cards = baseline.cards.map(|card| {
                Card::try_from_id(card.id() / 4 * 4 + map[usize::from(card.id() % 4)]).unwrap()
            });
            run.context("suits", i, map_index, &cards);
            for (original, changed) in baseline.cards.iter().zip(cards) {
                run.equal(original.id() / 4, changed.id() / 4);
                run.equal(changed.id() % 4, map[usize::from(original.id() % 4)]);
            }
            let (reference, candidate) = run.compare(cards);
            run.equal(reference, baseline.reference);
            run.equal(candidate, baseline.candidate);
            run.metamorphic_cases += 1;
        }
        for (permutation_index, permutation) in permutations.iter().enumerate() {
            let cards = permutation.map(|index| baseline.cards[index]);
            run.context("permutation", i, permutation_index, &cards);
            let mut before = baseline.cards.map(Card::id);
            let mut after = cards.map(Card::id);
            before.sort_unstable();
            after.sort_unstable();
            run.equal(before, after);
            let (reference, candidate) = run.compare(cards);
            run.equal(reference, baseline.reference);
            run.equal(candidate, baseline.candidate);
            run.metamorphic_cases += 1;
        }
    }
    run.equal(run.metamorphic_cases, 28_672);
}

fn subspace(run: &mut Run) {
    run.phase("subspace", 60);
    let fixed = parse::<2>("As Ah");
    let pool = parse::<14>("Ac Ad Kc Kd Kh Qc Qd Qh Jc Tc 5c 4c 3c 2c");
    let mut previous = None;
    for a in 0..10 {
        for b in a + 1..11 {
            for c in b + 1..12 {
                for d in c + 1..13 {
                    for e in d + 1..14 {
                        let indices = [a, b, c, d, e];
                        let cards = [
                            fixed[0], fixed[1], pool[a], pool[b], pool[c], pool[d], pool[e],
                        ];
                        run.context("subspace", run.subspace_cases as usize, 0, &cards);
                        if let Some(prior) = previous {
                            run.require(prior < indices, "subspace order");
                        } else {
                            run.equal(indices, [0, 1, 2, 3, 4]);
                        }
                        previous = Some(indices);
                        run.compare(cards);
                        run.subspace_cases += 1;
                    }
                }
            }
        }
    }
    run.equal(previous, Some([9, 10, 11, 12, 13]));
    run.equal(run.subspace_cases, 2_002);
}

#[test]
fn correctness_pass() {
    let mut run = Run::new();
    run.memory(0);
    goldens(&mut run);
    let hands = corpus(&mut run);
    let saved = differential(&mut run, &hands);
    metamorphic(&mut run, &saved);
    subspace(&mut run);
    run.check();
    run.equal(run.reference_calls, 96_466);
    run.equal(run.reference_returns, run.reference_calls);
    run.equal(run.candidate_calls, 96_306);
    run.equal(run.candidate_returns, run.candidate_calls);
    run.equal(run.reference_five, 2_022_202);
    run.equal(run.differential_cases, 65_536);
    println!(
        "P2.5-A PASS version=1 goldens={} differential={} metamorphic={} subspace={} reference_calls/returns={}/{} candidate_calls/returns={}/{} reference_five_charged={} coefficient_inspections={} scoped_peak_bytes={} duration={:?} mismatches=0; no benchmark/genuine equity",
        run.golden_cases,
        run.differential_cases,
        run.metamorphic_cases,
        run.subspace_cases,
        run.reference_calls,
        run.reference_returns,
        run.candidate_calls,
        run.candidate_returns,
        run.reference_five,
        run.coefficient_inspections,
        run.memory_peak,
        run.start.elapsed()
    );
}
