//! Development-only child protocol. No ordinary test evaluates a full matchup.
use std::io::{BufRead, BufReader, Read};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

const PAIR: &str = "Ac Ad|Ah As";
const AUTHORIZATION: &str = "EXECUTE-ONE-ACAD-AHAS";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Candidate {
    A,
    B,
    C,
    BR,
}

impl Candidate {
    fn parse(pair: &str) -> Result<Self, &'static str> {
        match pair {
            PAIR => Ok(Self::A),
            "As Kh|Qc Qd" => Ok(Self::B),
            "7c 6c|Ad Kh" => Ok(Self::C),
            "Qc Qd|As Kh" => Ok(Self::BR),
            _ => Err("unsupported pair"),
        }
    }
    fn pair(self) -> &'static str {
        match self {
            Self::A => PAIR,
            Self::B => "As Kh|Qc Qd",
            Self::C => "7c 6c|Ad Kh",
            Self::BR => "Qc Qd|As Kh",
        }
    }
    fn id(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::BR => "BR",
        }
    }
    fn authorization(self) -> &'static str {
        match self {
            Self::A => AUTHORIZATION,
            Self::B => "EXECUTE-ONE-PE3-CANDIDATE-B",
            Self::C => "EXECUTE-ONE-PE3-CANDIDATE-C",
            Self::BR => "EXECUTE-ONE-PE3-CANDIDATE-B-REVERSE",
        }
    }
    fn cards(self) -> [&'static str; 4] {
        match self {
            Self::A => ["Ac", "Ad", "Ah", "As"],
            Self::B => ["As", "Kh", "Qc", "Qd"],
            Self::C => ["7c", "6c", "Ad", "Kh"],
            Self::BR => ["Qc", "Qd", "As", "Kh"],
        }
    }
}

fn validate_candidate_guard(
    candidate: Candidate,
    authorization: &str,
    source: &str,
    reviewed: &str,
    release: bool,
    windows: bool,
    limits: [u64; 4],
) -> Result<(), &'static str> {
    if authorization != candidate.authorization() {
        return Err("authorization required");
    }
    validate_full_guard(AUTHORIZATION, PAIR, release, windows, limits)?;
    if source.len() != 40 || !source.bytes().all(|b| b.is_ascii_hexdigit()) || source != reviewed {
        return Err("reviewed source SHA required");
    }
    Ok(())
}

fn measurement_record(candidate: Candidate, source: &str, kernel_ns: u128) -> String {
    format!(
        "PE3_MEASUREMENT candidate={} pair={} source={source} kernel_ns={kernel_ns}",
        candidate.id(),
        candidate.pair().replace(' ', "_")
    )
}

fn result_equity(value: f64) -> String {
    // Shortest decimal representation that parses to the same f64. Fixed
    // fractional precision loses small values and breaks exact conversion checks.
    value.to_string()
}

#[test]
fn reversed_b_identity_requires_the_single_approved_orientation_and_card_order() {
    let candidate = Candidate::parse("Qc Qd|As Kh").expect("reversed B must be allowlisted");
    assert_eq!(candidate.id(), "BR");
    assert_eq!(candidate.pair(), "Qc Qd|As Kh");
    assert_eq!(candidate.cards(), ["Qc", "Qd", "As", "Kh"]);
    assert_eq!(
        candidate
            .cards()
            .map(|text| study_poker_engine::cards::Card::parse(text).unwrap().id()),
        [40, 41, 51, 46]
    );
    assert_eq!(Candidate::parse("As Kh|Qc Qd"), Ok(Candidate::B));
    assert_ne!(candidate, Candidate::B);
    for invalid in [
        "BR",
        "Qd Qc|As Kh",
        "Qc Qd|Kh As",
        "Qd Qc|Kh As",
        "Qc Qd |As Kh",
        "Qc Qd| As Kh",
        "Qc Qd|As Kh ",
        "qc qd|as kh",
        "Qc Qd|As Kh|Ac Ad",
        "Qc Qd|As Ks",
    ] {
        assert!(Candidate::parse(invalid).is_err(), "accepted {invalid}");
    }
    assert_eq!(
        measurement_record(candidate, &"a".repeat(40), 1_000_000),
        "PE3_MEASUREMENT candidate=BR pair=Qc_Qd|As_Kh source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa kernel_ns=1000000"
    );
}

#[test]
fn reversed_b_authorization_is_distinct_and_cannot_authorize_other_candidates() {
    let reversed = Candidate::parse("Qc Qd|As Kh").unwrap();
    let br_authorization = "EXECUTE-ONE-PE3-CANDIDATE-B-REVERSE";
    assert_eq!(reversed.authorization(), br_authorization);
    let source = "a".repeat(40);
    let limits = [115000, 120000, 536870912, 1048576];
    let candidates = [Candidate::A, Candidate::B, Candidate::C, reversed];
    for candidate in candidates {
        for authorization_owner in candidates {
            let result = validate_candidate_guard(
                candidate,
                authorization_owner.authorization(),
                &source,
                &source,
                true,
                true,
                limits,
            );
            if candidate == authorization_owner {
                assert_eq!(result, Ok(()));
            } else {
                assert_eq!(result, Err("authorization required"));
            }
        }
    }
    assert_eq!(
        validate_candidate_guard(reversed, "", &source, &source, true, true, limits),
        Err("authorization required")
    );
}

#[test]
fn reversed_b_guard_preserves_source_release_platform_and_every_limit_check() {
    let reversed = Candidate::parse("Qc Qd|As Kh").unwrap();
    let authorization = "EXECUTE-ONE-PE3-CANDIDATE-B-REVERSE";
    let source = "a".repeat(40);
    let limits = [115000, 120000, 536870912, 1048576];
    assert_eq!(
        validate_candidate_guard(
            reversed,
            authorization,
            &source,
            &source,
            true,
            true,
            limits
        ),
        Ok(())
    );
    for (actual, reviewed) in [
        ("".into(), source.clone()),
        ("bad".into(), source.clone()),
        ("g".repeat(40), source.clone()),
        (source.clone(), "".into()),
        (source.clone(), "b".repeat(40)),
    ] {
        assert_eq!(
            validate_candidate_guard(
                reversed,
                authorization,
                &actual,
                &reviewed,
                true,
                true,
                limits
            ),
            Err("reviewed source SHA required")
        );
    }
    assert_eq!(
        validate_candidate_guard(
            reversed,
            authorization,
            &source,
            &source,
            false,
            true,
            limits
        ),
        Err("release required")
    );
    assert_eq!(
        validate_candidate_guard(
            reversed,
            authorization,
            &source,
            &source,
            true,
            false,
            limits
        ),
        Err("Windows supervisor required")
    );
    for index in 0..limits.len() {
        for value in [limits[index] - 1, limits[index] + 1] {
            let mut invalid = limits;
            invalid[index] = value;
            assert_eq!(
                validate_candidate_guard(
                    reversed,
                    authorization,
                    &source,
                    &source,
                    true,
                    true,
                    invalid
                ),
                Err("incorrect limits")
            );
        }
    }
}

#[test]
fn reversed_b_count_predictions_follow_checked_player_swap_not_a_new_execution() {
    let reversed = Candidate::parse("Qc Qd|As Kh").unwrap();
    assert_eq!(reversed.cards(), ["Qc", "Qd", "As", "Kh"]);
    let mut original_holes = Candidate::B.cards();
    let mut reversed_holes = reversed.cards();
    original_holes.sort_unstable();
    reversed_holes.sort_unstable();
    assert_eq!(original_holes, reversed_holes); // Same exclusions, hence same boards.

    // Historical B1 integers, independently matched by Task 5C2. Swapping the
    // perspective exchanges W/L and H2/V2; it does not enumerate any new board.
    let [w, l, t, n, h2, v2]: [u64; 6] = [730541, 975909, 5854, 1712304, 1466936, 1957672];
    let prediction = [l, w, t, n, v2, h2];
    assert_eq!(
        prediction,
        [975909, 730541, 5854, 1712304, 1957672, 1466936]
    );
    let [rw, rl, rt, rn, rh2, rv2] = prediction;
    let independent_board_count = [48_u64, 47, 46, 45, 44]
        .into_iter()
        .try_fold(1_u64, |product, factor| product.checked_mul(factor))
        .unwrap()
        .checked_div(120)
        .unwrap();
    assert_eq!(rn, independent_board_count);
    assert_eq!(
        rw.checked_add(rl).and_then(|sum| sum.checked_add(rt)),
        Some(rn)
    );
    assert_eq!(
        rw.checked_mul(2).and_then(|twice| twice.checked_add(rt)),
        Some(rh2)
    );
    assert_eq!(
        rl.checked_mul(2).and_then(|twice| twice.checked_add(rt)),
        Some(rv2)
    );
    assert_eq!(rh2.checked_add(rv2), rn.checked_mul(2));
}

#[test]
fn historical_a_b_c_candidate_identities_remain_unchanged() {
    for (pair, id, authorization, cards) in [
        (
            "Ac Ad|Ah As",
            "A",
            "EXECUTE-ONE-ACAD-AHAS",
            ["Ac", "Ad", "Ah", "As"],
        ),
        (
            "As Kh|Qc Qd",
            "B",
            "EXECUTE-ONE-PE3-CANDIDATE-B",
            ["As", "Kh", "Qc", "Qd"],
        ),
        (
            "7c 6c|Ad Kh",
            "C",
            "EXECUTE-ONE-PE3-CANDIDATE-C",
            ["7c", "6c", "Ad", "Kh"],
        ),
    ] {
        let candidate = Candidate::parse(pair).unwrap();
        assert_eq!(candidate.pair(), pair);
        assert_eq!(candidate.id(), id);
        assert_eq!(candidate.authorization(), authorization);
        assert_eq!(candidate.cards(), cards);
    }
}

#[test]
fn candidate_allowlist_is_exact_oriented_and_not_an_execution_grant() {
    for (pair, expected) in [
        (PAIR, Candidate::A),
        ("As Kh|Qc Qd", Candidate::B),
        ("7c 6c|Ad Kh", Candidate::C),
        ("Qc Qd|As Kh", Candidate::BR),
    ] {
        assert_eq!(Candidate::parse(pair), Ok(expected));
        // Valid metadata still lacks permission to evaluate.
        assert_eq!(
            validate_candidate_guard(
                expected,
                "",
                &"a".repeat(40),
                &"a".repeat(40),
                true,
                true,
                [115000, 120000, 536870912, 1048576]
            ),
            Err("authorization required")
        );
    }
    for bad in [
        "",
        "A",
        "Ah As|Ac Ad",
        "Ad Kh|7c 6c",
        "Ad Ac|Ah As",
        "Ac Ad |Ah As",
        "As Kh|Qc Qd ",
        "As Kh|Qc Qd|7c 6c",
    ] {
        assert!(Candidate::parse(bad).is_err());
    }
}

#[test]
fn candidate_authorization_source_and_limits_fail_closed() {
    let source = "a".repeat(40);
    let guard = |c, a, s: &str, r: &str, release, windows, limits| {
        validate_candidate_guard(c, a, s, r, release, windows, limits)
    };
    let limits = [115000, 120000, 536870912, 1048576];
    for c in [Candidate::A, Candidate::B, Candidate::C, Candidate::BR] {
        assert_eq!(
            guard(c, c.authorization(), &source, &source, true, true, limits),
            Ok(())
        );
        assert!(guard(c, c.authorization(), "bad", &source, true, true, limits).is_err());
        assert!(
            guard(
                c,
                c.authorization(),
                &source,
                &"b".repeat(40),
                true,
                true,
                limits
            )
            .is_err()
        );
        assert!(guard(c, c.authorization(), &source, "", true, true, limits).is_err());
        assert!(guard(c, c.authorization(), &source, &source, false, true, limits).is_err());
        assert!(guard(c, c.authorization(), &source, &source, true, false, limits).is_err());
        assert!(
            guard(
                c,
                c.authorization(),
                &source,
                &source,
                true,
                true,
                [116000, 120000, 536870912, 1048576]
            )
            .is_err()
        );
    }
    assert!(
        guard(
            Candidate::B,
            AUTHORIZATION,
            &source,
            &source,
            true,
            true,
            limits
        )
        .is_err()
    );
    assert!(
        guard(
            Candidate::C,
            Candidate::B.authorization(),
            &source,
            &source,
            true,
            true,
            limits
        )
        .is_err()
    );
}

#[test]
fn candidate_card_mapping_and_exact_ignored_selection_are_bound_to_identity() {
    for (candidate, ids) in [
        (Candidate::A, [48, 49, 50, 51]),
        (Candidate::B, [51, 46, 40, 41]),
        (Candidate::C, [20, 16, 49, 46]),
        (Candidate::BR, [40, 41, 51, 46]),
    ] {
        assert_eq!(
            candidate
                .cards()
                .map(|s| study_poker_engine::cards::Card::parse(s).unwrap().id()),
            ids
        );
        let [h0, h1, v0, v1] = candidate.cards();
        assert_eq!(format!("{h0} {h1}|{v0} {v1}"), candidate.pair());
    }
    for name in ["pe3_supervisor_candidate", "pe3_exact_candidate"] {
        let args = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(exact_selection(
            &args(&[
                name,
                "--ignored",
                "--exact",
                "--nocapture",
                "--test-threads=1"
            ]),
            name
        ));
        for bad in [
            vec!["--ignored"],
            vec![name, "--ignored"],
            vec![name, "--ignored", "--exact", "another_test"],
            vec![name, name, "--ignored", "--exact"],
        ] {
            assert!(!exact_selection(&args(&bad), name));
        }
    }
}

fn require_windows() {
    if !cfg!(windows) {
        panic!("Windows supervisor required");
    }
}
fn require_release() {
    if cfg!(debug_assertions) {
        panic!("release required");
    }
}

fn exact_selection(args: &[String], name: &str) -> bool {
    args.iter().filter(|arg| arg.as_str() == name).count() == 1
        && args.iter().any(|arg| arg == "--ignored")
        && args.iter().any(|arg| arg == "--exact")
        && args.iter().all(|arg| {
            arg == name
                || ["--ignored", "--exact", "--nocapture", "--test-threads=1"]
                    .contains(&arg.as_str())
        })
}

fn require_exact_selection(name: &str) {
    assert!(
        exact_selection(&std::env::args().skip(1).collect::<Vec<_>>(), name),
        "explicit exact ignored test selection required"
    );
}

#[test]
fn full_entry_requires_exact_name_selection_and_rejects_broad_ignored_runs() {
    let args = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert!(exact_selection(
        &args(&[
            "pe3_supervisor_full",
            "--ignored",
            "--exact",
            "--nocapture",
            "--test-threads=1"
        ]),
        "pe3_supervisor_full"
    ));
    for items in [
        vec!["--ignored"],
        vec!["pe3_supervisor_full", "--ignored"],
        vec!["pe3_supervisor", "--ignored", "--exact"],
        vec!["pe3_supervisor_full", "--ignored", "--exact", "other_test"],
    ] {
        assert!(!exact_selection(&args(&items), "pe3_supervisor_full"));
    }
}

#[cfg(windows)]
#[path = "support/pe3_supervisor.rs"]
mod supervisor;

#[test]
#[ignore = "bounded Windows supervisor safety suite; no full authorization"]
fn pe3_supervisor_smoke() {
    #[cfg(windows)]
    supervisor::smoke();
    require_windows();
}

#[test]
#[ignore = "FULL MATCHUP supervisor: separate explicit owner execution authorization required"]
fn pe3_supervisor_full() {
    require_exact_selection("pe3_supervisor_full");
    require_windows();
    require_release();
    assert_eq!(
        setting("PE3_AUTHORIZATION"),
        AUTHORIZATION,
        "authorization required"
    );
    assert_eq!(setting("PE3_PAIR"), PAIR, "unsupported pair");
    #[cfg(windows)]
    supervisor::full();
}

#[test]
#[ignore = "FULL candidate supervisor: fresh candidate-specific execution approval required"]
fn pe3_supervisor_candidate() {
    require_exact_selection("pe3_supervisor_candidate");
    require_windows();
    require_release();
    let candidate = Candidate::parse(&setting("PE3_PAIR")).expect("unsupported pair");
    assert_eq!(
        setting("PE3_AUTHORIZATION"),
        candidate.authorization(),
        "authorization required"
    );
    #[cfg(windows)]
    supervisor::candidate_full(candidate);
}

fn validate_full_guard(
    authorization: &str,
    pair: &str,
    release: bool,
    windows: bool,
    limits: [u64; 4],
) -> Result<(), &'static str> {
    if pair != PAIR {
        return Err("unsupported pair");
    }
    if !release {
        return Err("release required");
    }
    if !windows {
        return Err("Windows supervisor required");
    }
    if limits != [115000, 120000, 536870912, 1048576] {
        return Err("incorrect limits");
    }
    if authorization != AUTHORIZATION {
        return Err("authorization required");
    }
    Ok(())
}

fn control_message(message: &str, nonce: &str) -> Result<bool, &'static str> {
    if message == format!("PING {nonce}") {
        Ok(false)
    } else if message == format!("CANCEL {nonce}") {
        Ok(true)
    } else {
        Err("invalid control message")
    }
}

struct Bridge {
    cancelled: Arc<AtomicBool>,
    state: Arc<AtomicU8>, // 0 live, 1 explicit cancellation, 2 lost/invalid control
    stopped: Arc<AtomicBool>,
    remaining: Duration,
}

impl Bridge {
    fn start(
        reader: impl Read + Send + 'static,
        nonce: String,
        max_ms: u64,
    ) -> Result<Self, &'static str> {
        let (sender, receiver) = mpsc::sync_channel(8);
        thread::spawn(move || {
            // Supervisor writes only short fixed protocol lines. A bounded read
            // also prevents an invalid sender from allocating an unlimited line.
            let mut input = BufReader::new(reader);
            loop {
                let mut line = Vec::new();
                let read = input.by_ref().take(256).read_until(b'\n', &mut line);
                if read.is_err() || line.is_empty() || line.last() != Some(&b'\n') {
                    break;
                }
                let Ok(text) = String::from_utf8(line) else {
                    break;
                };
                if sender
                    .send(text.trim_end_matches(['\r', '\n']).to_owned())
                    .is_err()
                {
                    break;
                }
            }
        });
        let start = receiver
            .recv_timeout(Duration::from_secs(1))
            .map_err(|_| "missing supervisor handshake")?;
        let fields: Vec<_> = start.split(' ').collect();
        if fields.len() != 3 || fields[0] != "START" || fields[1] != nonce {
            return Err("invalid supervisor handshake");
        }
        let remaining_ms = fields[2].parse::<u64>().map_err(|_| "invalid deadline")?;
        if remaining_ms == 0 || remaining_ms > max_ms {
            return Err("invalid deadline");
        }
        let bridge = Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            state: Arc::new(AtomicU8::new(0)),
            stopped: Arc::new(AtomicBool::new(false)),
            remaining: Duration::from_millis(remaining_ms),
        };
        let cancelled = Arc::clone(&bridge.cancelled);
        let state = Arc::clone(&bridge.state);
        let stopped = Arc::clone(&bridge.stopped);
        thread::spawn(move || {
            let mut heartbeat = Instant::now();
            while !stopped.load(Ordering::Relaxed) {
                let outcome = match receiver.recv_timeout(Duration::from_millis(100)) {
                    Ok(message) => match control_message(&message, &nonce) {
                        Ok(false) => {
                            heartbeat = Instant::now();
                            0
                        }
                        Ok(true) => 1,
                        Err(_) => 2,
                    },
                    Err(mpsc::RecvTimeoutError::Timeout)
                        if heartbeat.elapsed() < Duration::from_millis(750) =>
                    {
                        0
                    }
                    Err(_) => 2,
                };
                if outcome != 0 {
                    state.store(outcome, Ordering::Relaxed);
                    cancelled.store(true, Ordering::Release);
                    break;
                }
            }
        });
        Ok(bridge)
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
    }
}

#[test]
fn pipe_cancellation_updates_the_child_owned_atomic_flag() {
    let bridge = Bridge::start(
        std::io::Cursor::new(b"START abc 50\nCANCEL abc\n"),
        "abc".into(),
        100,
    )
    .unwrap();
    let until = Instant::now() + Duration::from_secs(1);
    while !bridge.cancelled.load(Ordering::Relaxed) && Instant::now() < until {
        thread::yield_now();
    }
    assert!(bridge.cancelled.load(Ordering::Relaxed));
    assert_eq!(bridge.state.load(Ordering::Relaxed), 1);
    assert!(bridge.remaining <= Duration::from_millis(50));
}

#[test]
fn absent_stale_or_expired_handshake_fails_before_calculation() {
    for bytes in [
        b"".as_slice(),
        b"START stale 50\n",
        b"START abc 0\n",
        b"START abc 101\n",
    ] {
        assert!(Bridge::start(std::io::Cursor::new(bytes.to_vec()), "abc".into(), 100).is_err());
    }
}

#[test]
fn lost_pipe_is_cancellation_not_an_unlimited_run() {
    let bridge = Bridge::start(std::io::Cursor::new(b"START abc 50\n"), "abc".into(), 100).unwrap();
    let until = Instant::now() + Duration::from_secs(1);
    while !bridge.cancelled.load(Ordering::Relaxed) && Instant::now() < until {
        thread::yield_now();
    }
    assert!(bridge.cancelled.load(Ordering::Relaxed));
    assert_eq!(bridge.state.load(Ordering::Relaxed), 2);
}

fn setting(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}

fn number(name: &str) -> u64 {
    setting(name)
        .parse()
        .expect("supervisor numeric configuration required")
}

fn connect() -> Bridge {
    let nonce = setting("PE3_NONCE");
    assert!(
        nonce.len() == 32 && nonce.bytes().all(|b| b.is_ascii_hexdigit()),
        "supervisor nonce required"
    );
    assert!(
        number("PE3_SUPERVISOR_PID") > 0,
        "supervisor identity required"
    );
    #[cfg(windows)]
    assert!(
        supervisor::verify_membership(&nonce),
        "active supervisor Job Object required"
    );
    require_windows();
    println!("PE3_READY={}:{}", std::process::id(), nonce);
    Bridge::start(std::io::stdin(), nonce, number("PE3_COOP_MS"))
        .expect("active supervisor and valid deadline required")
}

#[test]
#[ignore = "dedicated bounded child; invoke only through the Windows supervisor"]
fn pe3_supervised_smoke() {
    require_windows();
    assert_eq!(setting("PE3_MODE"), "smoke");
    assert!(
        setting("PE3_AUTHORIZATION").is_empty(),
        "smoke must never enable full authorization"
    );
    let fixture = setting("PE3_FIXTURE");
    assert!(
        [
            "success",
            "cancel",
            "uncooperative",
            "memory",
            "log",
            "expired",
            "deadline"
        ]
        .contains(&fixture.as_str())
    );
    let bridge = connect();
    if fixture == "success" {
        println!("PE3_SMOKE_SUCCESS");
        return;
    }
    let mut memory = if fixture == "memory" {
        vec![0_u8; 4 * 1024 * 1024]
    } else {
        Vec::new()
    };
    for byte in memory.iter_mut().step_by(4096) {
        *byte = 1;
    }
    if fixture == "log" {
        println!("{}", "x".repeat(8192));
    }
    let until = Instant::now() + Duration::from_secs(4);
    let deadline = Instant::now() + bridge.remaining;
    while Instant::now() < until {
        std::hint::black_box(&memory);
        if matches!(fixture.as_str(), "cancel" | "deadline" | "expired") {
            if bridge.cancelled.load(Ordering::Acquire) {
                println!(
                    "PE3_CANCELLED state={}",
                    bridge.state.load(Ordering::Relaxed)
                );
                std::process::exit(20);
            }
            if Instant::now() >= deadline {
                println!("PE3_DEADLINE completed=0");
                std::process::exit(21);
            }
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("bounded smoke fallback elapsed without supervisor termination");
}

#[test]
#[ignore = "FULL MATCHUP: separate owner authorization and active release supervisor required"]
fn pe3_exact_acad_ahas() {
    require_exact_selection("pe3_exact_acad_ahas");
    // This is deliberately checked before connecting, allocating or evaluating.
    assert_eq!(
        setting("PE3_AUTHORIZATION"),
        AUTHORIZATION,
        "authorization required"
    );
    assert_eq!(setting("PE3_MODE"), "full", "full supervisor mode required");
    validate_full_guard(
        &setting("PE3_AUTHORIZATION"),
        &setting("PE3_PAIR"),
        !cfg!(debug_assertions),
        cfg!(windows),
        [
            number("PE3_COOP_MS"),
            number("PE3_HARD_MS"),
            number("PE3_MEMORY_BYTES"),
            number("PE3_LOG_BYTES"),
        ],
    )
    .expect("full guard rejected");
    assert_eq!(setting("PE3_TOOLCHAIN"), "1.100.1");
    let sha = setting("PE3_SOURCE_SHA");
    assert!(
        sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
        "source identity required"
    );
    let bridge = connect();
    execute_candidate(Candidate::A, &sha, bridge);
}

#[test]
#[ignore = "FULL candidate child: only an authorized exact Windows supervisor entry may launch"]
fn pe3_exact_candidate() {
    require_exact_selection("pe3_exact_candidate");
    let candidate = Candidate::parse(&setting("PE3_PAIR")).expect("unsupported pair");
    // Configuration is not permission: fail before READY or kernel construction.
    assert_eq!(
        setting("PE3_AUTHORIZATION"),
        candidate.authorization(),
        "authorization required"
    );
    assert_eq!(setting("PE3_MODE"), "full", "full supervisor mode required");
    let sha = setting("PE3_SOURCE_SHA");
    validate_candidate_guard(
        candidate,
        &setting("PE3_AUTHORIZATION"),
        &sha,
        &setting("PE3_REVIEWED_SHA"),
        !cfg!(debug_assertions),
        cfg!(windows),
        [
            number("PE3_COOP_MS"),
            number("PE3_HARD_MS"),
            number("PE3_MEMORY_BYTES"),
            number("PE3_LOG_BYTES"),
        ],
    )
    .expect("candidate guard rejected");
    assert_eq!(setting("PE3_TOOLCHAIN"), "1.100.1");
    let bridge = connect();
    execute_candidate(candidate, &sha, bridge);
}

fn execute_candidate(candidate: Candidate, sha: &str, bridge: Bridge) {
    use study_poker_engine::cards::Card;
    use study_poker_engine::combos::Combo;
    use study_poker_engine::equity::{EquityControl, EquityError, exact_equity};
    let [h0, h1, v0, v1] = candidate.cards().map(|text| Card::parse(text).unwrap());
    let hero = Combo::new(h0, h1).unwrap();
    let villain = Combo::new(v0, v1).unwrap();
    let control = EquityControl::new(&bridge.cancelled, Instant::now() + bridge.remaining);
    // Complete kernel call, not evaluator-only time. No per-board instrumentation.
    let started = Instant::now();
    let result = exact_equity(hero, villain, &control);
    let kernel_ns = started.elapsed().as_nanos();
    println!("{}", measurement_record(candidate, sha, kernel_ns));
    match result {
        Ok(result) => println!(
            "PE3_RESULT W={} L={} T={} N={} H2={} V2={} Hero={} Villain={}",
            result.wins(),
            result.losses(),
            result.ties(),
            result.total_boards(),
            result.hero_twice_numerator(),
            result.villain_twice_numerator(),
            result_equity(result.hero_equity()),
            result_equity(result.villain_equity())
        ),
        Err(EquityError::Cancelled { completed_boards }) => {
            println!(
                "PE3_CANCELLED completed={completed_boards} state={}",
                bridge.state.load(Ordering::Relaxed)
            );
            std::process::exit(20);
        }
        Err(EquityError::DeadlineExceeded { completed_boards }) => {
            println!("PE3_DEADLINE completed={completed_boards}");
            std::process::exit(21);
        }
        Err(error) => panic!("PE3_ERROR {error}"),
    }
}

#[test]
fn full_guard_denies_missing_authorization_before_any_work() {
    assert_eq!(
        validate_full_guard("", PAIR, true, true, [115000, 120000, 536870912, 1048576]),
        Err("authorization required")
    );
}

#[test]
fn wrong_pairs_modes_platforms_and_limits_fail_closed() {
    // Negative guard checks only: never enable the full-run authorization.
    for (pair, release, windows, limits, expected) in [
        (
            "Ah As|Ac Ad",
            true,
            true,
            [115000, 120000, 536870912, 1048576],
            "unsupported pair",
        ),
        (
            PAIR,
            false,
            true,
            [115000, 120000, 536870912, 1048576],
            "release required",
        ),
        (
            PAIR,
            true,
            false,
            [115000, 120000, 536870912, 1048576],
            "Windows supervisor required",
        ),
        (
            PAIR,
            true,
            true,
            [116000, 120000, 536870912, 1048576],
            "incorrect limits",
        ),
    ] {
        assert_eq!(
            validate_full_guard("", pair, release, windows, limits),
            Err(expected)
        );
    }
}

#[test]
fn pipe_messages_require_the_current_nonce_and_explicit_cancel() {
    assert_eq!(control_message("PING abc", "abc"), Ok(false));
    assert_eq!(control_message("CANCEL abc", "abc"), Ok(true));
    for message in [
        "PING stale",
        "CANCEL stale",
        "START abc",
        "",
        "CANCEL abc extra",
    ] {
        assert!(control_message(message, "abc").is_err());
    }
}
