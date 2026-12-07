//! Mathematical reference fixtures and historical Windows calibration adapter.
//!
//! The owner discontinued this process harness. All ignored entries reject
//! execution. The independent sample, complete-result parser, cancellation and
//! deadline checks, and ceilings remain frozen in place because they share the
//! adapter. Portable extraction requires a separate task; no calibration runs here.
use std::io::{BufRead, BufReader, Read};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;
use std::time::Instant;

#[allow(dead_code)] // Shared test APIs also serve the Task 5A differential crate.
#[path = "support/reference_equity.rs"]
mod reference_equity;

const AUTHORIZATION: &str = "EXECUTE-ONE-PE3-REFERENCE-B-256";
const PAIR: &str = "As Kh|Qc Qd";
const SELECTOR: &str = "lex-spread-v1";

fn reject_retired_execution() {
    panic!("retired Windows PE3 harness: execution is disabled by owner directive");
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Limits {
    cooperative_ms: u64,
    hard_ms: u64,
    memory: usize,
    output: usize,
    gap_ms: u64,
}
const CEILINGS: Limits = Limits {
    cooperative_ms: 115000,
    hard_ms: 120000,
    memory: 536870912,
    output: 1048576,
    gap_ms: 250,
};

#[derive(Clone)]
struct SampleConfig {
    pair: String,
    selector: String,
    count: usize,
    ordinals: Vec<u64>,
}
fn fixed_config() -> SampleConfig {
    SampleConfig {
        pair: PAIR.into(),
        selector: SELECTOR.into(),
        count: 256,
        ordinals: reference_equity::spread_ordinals(256).unwrap(),
    }
}

struct Guard<'a> {
    authorization: &'a str,
    source: &'a str,
    reviewed: &'a str,
    status: &'a str,
    attempt: &'a str,
    permit_bound: bool,
    release: bool,
    windows: bool,
    limits: Limits,
}

fn validate_config(config: &SampleConfig) -> Result<(), &'static str> {
    if config.pair != PAIR
        || config.selector != SELECTOR
        || config.count != 256
        || config.ordinals != fixed_config().ordinals
    {
        return Err("incorrect reference sample identity");
    }
    Ok(())
}
fn hex_identity(text: &str, len: usize) -> bool {
    text.len() == len && text.bytes().all(|b| b.is_ascii_hexdigit())
}
fn validate_guard(guard: &Guard<'_>, config: &SampleConfig) -> Result<(), &'static str> {
    if guard.authorization != AUTHORIZATION {
        return Err("reference authorization required");
    }
    validate_config(config)?;
    if !hex_identity(guard.source, 40)
        || guard.source != guard.reviewed
        || !guard.status.trim().is_empty()
    {
        return Err("reviewed clean reference source required");
    }
    if !guard.permit_bound || !hex_identity(guard.attempt, 32) {
        return Err("fresh bound one-use reference permit required");
    }
    if !guard.release || !guard.windows {
        return Err("Windows release reference supervisor required");
    }
    let l = guard.limits;
    if l.cooperative_ms == 0
        || l.cooperative_ms > CEILINGS.cooperative_ms
        || l.hard_ms < 1000
        || l.hard_ms <= l.cooperative_ms
        || l.hard_ms > CEILINGS.hard_ms
        || l.memory == 0
        || l.memory > CEILINGS.memory
        || l.output <= 65536
        || l.output > CEILINGS.output
        || l.gap_ms == 0
        || l.gap_ms > CEILINGS.gap_ms
    {
        return Err("reference ceilings exceeded or invalid");
    }
    Ok(())
}
fn exact_selection(args: &[String], name: &str) -> bool {
    let allowed = [
        name,
        "--ignored",
        "--exact",
        "--nocapture",
        "--test-threads=1",
    ];
    [name, "--ignored", "--exact"]
        .into_iter()
        .all(|s| args.iter().filter(|a| a.as_str() == s).count() == 1)
        && args.iter().all(|arg| {
            allowed.contains(&arg.as_str()) && args.iter().filter(|a| *a == arg).count() == 1
        })
}
fn permit_text(source: &str, attempt: &str) -> String {
    format!(
        "PE3_REF_PERMIT_V1\ncheckout={}\nsource={source}\nattempt={attempt}\npair=As_Kh|Qc_Qd\nselector=lex-spread-v1\ncount=256\n",
        env!("CARGO_MANIFEST_DIR").replace('\\', "/")
    )
}
fn validate_permit(text: &str, source: &str, attempt: &str) -> Result<(), &'static str> {
    if !hex_identity(source, 40)
        || !hex_identity(attempt, 32)
        || text != permit_text(source, attempt)
    {
        return Err("invalid or unbound reference permit");
    }
    Ok(())
}
fn validate_sample(
    text: &str,
    source: &str,
    attempt: &str,
    elapsed_ms: u128,
) -> Result<u128, &'static str> {
    if text.len() > CEILINGS.output || text.contains("PE3_RESULT") || text.contains("PE3_VERIFIED")
    {
        return Err("not a reference sample record");
    }
    let mut progress = Vec::new();
    let mut result = None;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("PE3_REF_PROGRESS processed=") {
            if result.is_some() {
                return Err("progress after result");
            }
            let processed = value.parse::<usize>().map_err(|_| "invalid progress")?;
            if processed.to_string() != value {
                return Err("noncanonical progress");
            }
            progress.push(processed);
        } else if line.starts_with("PE3_REF_SAMPLE ") {
            if result.is_some() {
                return Err("duplicate reference result");
            }
            result = Some(line);
        } else if line.starts_with("PE3_REF_") {
            return Err("unknown reference record");
        }
    }
    if progress != [64, 128, 192, 256] {
        return Err("incomplete or nonmonotonic progress");
    }
    let fields: Vec<_> = result
        .ok_or("complete reference sample required")?
        .split_whitespace()
        .collect();
    if fields.len() != 11
        || fields[1] != "candidate=B"
        || fields[2] != "pair=As_Kh|Qc_Qd"
        || fields[3] != "selector=lex-spread-v1"
        || fields[4] != "count=256"
        || fields[8] != format!("source={source}")
        || fields[9] != format!("attempt={attempt}")
    {
        return Err("incorrect reference result identity");
    }
    let mut counts = [0_u64; 3];
    for ((value, label), count) in fields[5..8].iter().zip(["W=", "L=", "T="]).zip(&mut counts) {
        let decimal = value.strip_prefix(label).ok_or("invalid sample field")?;
        *count = decimal.parse().map_err(|_| "invalid sample count")?;
        if count.to_string() != decimal {
            return Err("noncanonical sample count");
        }
    }
    if counts[0]
        .checked_add(counts[1])
        .and_then(|s| s.checked_add(counts[2]))
        != Some(256)
        || counts != [114, 142, 0]
    {
        return Err("sample regression or conservation failed");
    }
    let value = fields[10]
        .strip_prefix("kernel_ns=")
        .ok_or("sample timing required")?;
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid sample time");
    }
    let ns = value.parse::<u128>().map_err(|_| "invalid sample time")?;
    if ns == 0
        || ns > u128::from(CEILINGS.hard_ms) * 1_000_000
        || ns >= elapsed_ms.saturating_add(1).saturating_mul(1_000_000)
    {
        return Err("sample time outside supervisor window");
    }
    Ok(ns)
}

fn synthetic_guard<'a>(source: &'a str, attempt: &'a str) -> Guard<'a> {
    Guard {
        authorization: AUTHORIZATION,
        source,
        reviewed: source,
        status: "",
        attempt,
        permit_bound: true,
        release: true,
        windows: true,
        limits: CEILINGS,
    }
}

fn sample_text(source: &str, attempt: &str) -> String {
    format!(
        "PE3_REF_PROGRESS processed=64\nPE3_REF_PROGRESS processed=128\nPE3_REF_PROGRESS processed=192\nPE3_REF_PROGRESS processed=256\nPE3_REF_SAMPLE candidate=B pair=As_Kh|Qc_Qd selector=lex-spread-v1 count=256 W=114 L=142 T=0 source={source} attempt={attempt} kernel_ns=1000000\n"
    )
}

#[test]
fn candidate_sample_and_every_ordinal_are_bound_exactly() {
    let config = fixed_config();
    assert_eq!(validate_config(&config), Ok(()));
    for pair in [
        "",
        "Qc Qd|As Kh",
        "As Kh |Qc Qd",
        "As Kh|Qc Qd ",
        "Ac Ad|Ah As",
        "As Kh|Qc Qd|7c 6c",
    ] {
        let mut changed = config.clone();
        changed.pair = pair.into();
        assert!(validate_config(&changed).is_err());
    }
    for count in [0, 1, 255, 257, 1_712_304] {
        let mut changed = config.clone();
        changed.count = count;
        assert!(validate_config(&changed).is_err());
    }
    let mut changed = config.clone();
    changed.selector = "other".into();
    assert!(validate_config(&changed).is_err());
    for i in 0..256 {
        let mut changed = config.clone();
        changed.ordinals[i] += 1;
        assert!(validate_config(&changed).is_err(), "ordinal {i}");
    }
    let mut changed = config.clone();
    changed.ordinals.pop();
    assert!(validate_config(&changed).is_err());
    let mut changed = config.clone();
    changed.ordinals.reverse();
    assert!(validate_config(&changed).is_err());
    let mut changed = config.clone();
    changed.ordinals[1] = changed.ordinals[0];
    assert!(validate_config(&changed).is_err());
    let cards = |a, b| {
        study_poker_engine::combos::Combo::new(
            study_poker_engine::cards::Card::parse(a).unwrap(),
            study_poker_engine::cards::Card::parse(b).unwrap(),
        )
        .unwrap()
    };
    let h = cards("As", "Kh");
    let v = cards("Qc", "Qd");
    let boards = reference_equity::ReferenceBoards::new(h, v)
        .unwrap()
        .select(&config.ordinals)
        .unwrap();
    let unique: std::collections::HashSet<_> = boards.iter().map(|b| b.map(|c| c.id())).collect();
    assert_eq!(unique.len(), 256);
    for board in boards {
        let all: std::collections::HashSet<_> = h
            .cards()
            .into_iter()
            .chain(v.cards())
            .chain(board)
            .collect();
        assert_eq!(all.len(), 9);
    }
}

#[test]
fn authorization_source_platform_permit_and_ceilings_fail_closed() {
    let source = "a".repeat(40);
    let attempt = "b".repeat(32);
    let config = fixed_config();
    assert_eq!(
        validate_guard(&synthetic_guard(&source, &attempt), &config),
        Ok(())
    );
    for index in 0..16 {
        let mut guard = synthetic_guard(&source, &attempt);
        match index {
            0 => guard.authorization = "",
            1 => guard.authorization = "EXECUTE-ONE-PE3-CANDIDATE-B",
            2 => guard.reviewed = "wrong",
            3 => guard.status = "?? unreviewed.txt\n",
            4 => guard.release = false,
            5 => guard.windows = false,
            6 => guard.permit_bound = false,
            7 => guard.attempt = "reused-or-missing",
            8 => guard.limits.hard_ms = 120001,
            9 => guard.limits.cooperative_ms = 115001,
            10 => guard.limits.memory = 536870913,
            11 => guard.limits.output = 1048577,
            12 => guard.limits.gap_ms = 251,
            13 => guard.limits.cooperative_ms = 0,
            14 => guard.limits.hard_ms = guard.limits.cooperative_ms,
            _ => {
                guard.limits.cooperative_ms = 1;
                guard.limits.hard_ms = 2;
            }
        }
        assert!(
            validate_guard(&guard, &config).is_err(),
            "guard case {index}"
        );
    }
}

#[test]
fn exact_ignored_selection_rejects_broad_or_extra_options() {
    for name in [
        "pe3_reference_supervisor_calibration",
        "pe3_reference_calibration_child",
        "pe3_reference_supervisor_smoke",
        "pe3_reference_synthetic_child",
    ] {
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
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
            vec![name, "--ignored", "--exact", "other"],
            vec![name, name, "--ignored", "--exact"],
            vec![name, "--ignored", "--exact", "--skip=guard"],
            vec![name, "--ignored", "--exact", "--ignored"],
        ] {
            assert!(!exact_selection(&args(&bad), name));
        }
    }
}

#[test]
fn one_use_permit_is_bound_to_source_attempt_and_sample() {
    let source = "a".repeat(40);
    let attempt = "b".repeat(32);
    let text = format!(
        "PE3_REF_PERMIT_V1\ncheckout={}\nsource={source}\nattempt={attempt}\npair=As_Kh|Qc_Qd\nselector=lex-spread-v1\ncount=256\n",
        env!("CARGO_MANIFEST_DIR").replace('\\', "/")
    );
    assert_eq!(validate_permit(&text, &source, &attempt), Ok(()));
    for changed in [
        text.replace("count=256", "count=255"),
        text.replace("candidate=B", "candidate=C") + "extra\n",
        text.replace(&source, &"c".repeat(40)),
        text.replace(&attempt, &"d".repeat(32)),
        text.repeat(2),
    ] {
        assert!(validate_permit(&changed, &source, &attempt).is_err());
    }
}

#[test]
fn complete_sample_protocol_is_distinct_exact_and_never_accepts_partial_work() {
    let source = "a".repeat(40);
    let attempt = "b".repeat(32);
    let text = sample_text(&source, &attempt);
    assert_eq!(validate_sample(&text, &source, &attempt, 10), Ok(1_000_000));
    for bad in [
        text.repeat(2),
        text.replace("W=114", "W=113"),
        text.replace("L=142", "L=143"),
        text.replace("T=0", "T=18446744073709551615"),
        text.replace("count=256", "count=1712304"),
        text.replace("candidate=B", "candidate=C"),
        text.replace("processed=128", "processed=64"),
        text.replace("PE3_REF_PROGRESS processed=256\n", ""),
        text.replace("kernel_ns=1000000", "kernel_ns=0"),
        text.replace("kernel_ns=1000000", "kernel_ns=11000000"),
        text.replace(&source, &"c".repeat(40)),
        text.replace(&attempt, &"d".repeat(32)),
        text.replace("PE3_REF_SAMPLE", "PE3_RESULT"),
        text.clone() + "PE3_VERIFIED fake\n",
        text.clone() + "PE3_REF_SAMPLE malformed\n",
    ] {
        assert!(
            validate_sample(&bad, &source, &attempt, 10).is_err(),
            "accepted {bad}"
        );
    }
    assert!(validate_sample("", &source, &attempt, 10).is_err());
}

#[test]
fn monitoring_gap_includes_fractional_overrun() {
    assert!(!monitor_late(Duration::from_millis(250), 250));
    assert!(monitor_late(
        Duration::from_millis(250) + Duration::from_nanos(1),
        250
    ));
}

#[test]
fn malformed_numeric_reference_records_are_not_canonical_sample_evidence() {
    let source = "a".repeat(40);
    let attempt = "b".repeat(32);
    let text = sample_text(&source, &attempt);
    for bad in [
        text.replace("W=114", "W=+114"),
        text.replace("W=114", "W=0114"),
        text.replace("processed=64", "processed=+64"),
    ] {
        assert!(validate_sample(&bad, &source, &attempt, 10).is_err());
    }
}
fn monitor_late(gap: Duration, limit: u64) -> bool {
    gap > Duration::from_millis(limit)
}

fn ready_state(output: &str, pid: u32, nonce: &str, entry: &str) -> Result<bool, &'static str> {
    let expected = format!("PE3_REF_READY={pid}:{nonce}");
    let prefix = format!("test {entry} ... ");
    let mut seen = false;
    for fragment in output.split_inclusive('\n') {
        if !fragment.contains("PE3_REF_READY") {
            continue;
        }
        let line = fragment.trim_end_matches('\n').trim_end_matches('\r');
        let token = line.strip_prefix(&prefix).unwrap_or(line);
        if !fragment.ends_with('\n') {
            if !seen && expected.starts_with(token) {
                return Ok(false);
            }
            return Err("incomplete or duplicate reference READY");
        }
        if seen || token != expected {
            return Err("malformed, stale or duplicate reference READY");
        }
        seen = true;
    }
    Ok(seen)
}

#[test]
fn ready_requires_one_complete_exact_pid_nonce_record_and_known_libtest_prefix() {
    let nonce = "a".repeat(32);
    let expected = format!("PE3_REF_READY=17:{nonce}");
    assert_eq!(
        ready_state(&(expected.clone() + "\n"), 17, &nonce, "child"),
        Ok(true)
    );
    assert_eq!(
        ready_state(&format!("test child ... {expected}\n"), 17, &nonce, "child"),
        Ok(true)
    );
    for bad in [
        expected.clone(),
        format!("{expected}suffix\n"),
        format!("arbitrary {expected}\n"),
        format!("test other ... {expected}\n"),
        format!("{expected}\n{expected}\n"),
        format!("PE3_REF_READY=18:{nonce}\n"),
        format!("PE3_REF_READY=17:{}\n", "b".repeat(32)),
    ] {
        assert_ne!(
            ready_state(&bad, 17, &nonce, "child"),
            Ok(true),
            "accepted {bad}"
        );
    }
    assert_eq!(
        ready_state("\nrunning 1 test\n", 17, &nonce, "child"),
        Ok(false)
    );
}

fn setting(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}
fn number(name: &str) -> u64 {
    setting(name)
        .parse()
        .expect("explicit reference numeric configuration required")
}
fn require_selection(name: &str) {
    assert!(
        exact_selection(&std::env::args().skip(1).collect::<Vec<_>>(), name),
        "exact ignored reference selection required"
    );
}
fn require_windows() {
    if !cfg!(windows) {
        panic!("Windows reference supervisor required");
    }
}
fn require_no_production_authorization() {
    assert!(
        !std::env::vars_os().any(|(name, _)| {
            let name = name.to_string_lossy();
            name.starts_with("PE3") && !name.starts_with("PE3_REF_")
        }),
        "production PE3 environment forbidden in reference supervisor"
    );
}
#[cfg(windows)]
fn ordinal_text(ordinals: &[u64]) -> String {
    ordinals
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(",")
}
fn config_from_env() -> SampleConfig {
    let text = setting("PE3_REF_ORDINALS");
    assert!(text.len() <= 4096, "bounded reference ordinal config");
    let ordinals = text
        .split(',')
        .take(257)
        .map(|s| s.parse().expect("reference ordinal integer"))
        .collect();
    let count = setting("PE3_REF_COUNT");
    assert_eq!(count, "256", "exact reference sample count required");
    SampleConfig {
        pair: setting("PE3_REF_PAIR"),
        selector: setting("PE3_REF_SELECTOR"),
        count: 256,
        ordinals,
    }
}
fn limits_from_env() -> Limits {
    Limits {
        cooperative_ms: number("PE3_REF_COOP_MS"),
        hard_ms: number("PE3_REF_HARD_MS"),
        memory: usize::try_from(number("PE3_REF_MEMORY_BYTES")).unwrap(),
        output: usize::try_from(number("PE3_REF_LOG_BYTES")).unwrap(),
        gap_ms: number("PE3_REF_GAP_MS"),
    }
}
fn connect() -> Bridge {
    let nonce = setting("PE3_REF_NONCE");
    assert!(hex_identity(&nonce, 32), "reference nonce required");
    assert!(
        number("PE3_REF_SUPERVISOR_PID") > 0,
        "reference supervisor PID required"
    );
    #[cfg(windows)]
    assert!(
        supervisor::verify_membership(&nonce),
        "reference Job membership required before READY"
    );
    require_windows();
    println!("PE3_REF_READY={}:{}", std::process::id(), nonce);
    Bridge::start(std::io::stdin(), nonce, number("PE3_REF_COOP_MS"))
        .expect("reference START handshake required")
}
fn checkpoint(bridge: &Bridge, deadline: Instant) -> Result<(), reference_equity::OracleError> {
    if bridge.cancelled.load(Ordering::Acquire) {
        return Err(reference_equity::OracleError::Cancelled);
    }
    if Instant::now() >= deadline {
        return Err(reference_equity::OracleError::DeadlineExceeded);
    }
    Ok(())
}

#[test]
#[ignore = "retired Windows harness: genuine execution is disabled"]
fn pe3_reference_supervisor_calibration() {
    reject_retired_execution();
    require_selection("pe3_reference_supervisor_calibration");
    assert_eq!(
        setting("PE3_REF_AUTHORIZATION"),
        AUTHORIZATION,
        "reference authorization required"
    );
    require_windows();
    #[cfg(windows)]
    supervisor::calibration();
}

#[test]
#[ignore = "retired Windows harness: genuine execution is disabled"]
fn pe3_reference_calibration_child() {
    reject_retired_execution();
    require_selection("pe3_reference_calibration_child");
    assert_eq!(
        setting("PE3_REF_AUTHORIZATION"),
        AUTHORIZATION,
        "reference authorization required"
    );
    require_no_production_authorization();
    require_windows();
    assert_eq!(setting("PE3_REF_MODE"), "calibration");
    assert_eq!(setting("PE3_REF_TOOLCHAIN"), "1.100.1");
    let config = config_from_env();
    let limits = limits_from_env();
    let source = setting("PE3_REF_SOURCE_SHA");
    let attempt = setting("PE3_REF_ATTEMPT");
    let nonce = setting("PE3_REF_NONCE");
    assert!(hex_identity(&nonce, 32));
    #[cfg(windows)]
    supervisor::child_attestation(&source, &attempt, &nonce);
    validate_guard(
        &Guard {
            authorization: &setting("PE3_REF_AUTHORIZATION"),
            source: &source,
            reviewed: &setting("PE3_REF_REVIEWED_SHA"),
            status: "",
            attempt: &attempt,
            permit_bound: true,
            release: !cfg!(debug_assertions),
            windows: cfg!(windows),
            limits,
        },
        &config,
    )
    .expect("child reference guard rejected");
    let bridge = connect();
    let deadline = Instant::now() + bridge.remaining;
    let result = reference_sample(&config, &bridge, deadline).and_then(|value| {
        checkpoint(&bridge, deadline)?;
        Ok(value)
    });
    match result {
        Ok((counts, ns)) => println!(
            "PE3_REF_SAMPLE candidate=B pair=As_Kh|Qc_Qd selector=lex-spread-v1 count=256 W={} L={} T={} source={source} attempt={attempt} kernel_ns={ns}",
            counts[0], counts[1], counts[2]
        ),
        Err(reference_equity::OracleError::Cancelled) => {
            println!("PE3_REF_CANCELLED");
            std::process::exit(20);
        }
        Err(reference_equity::OracleError::DeadlineExceeded) => {
            println!("PE3_REF_DEADLINE");
            std::process::exit(21);
        }
        Err(error) => panic!("reference sample error {error:?}"),
    }
}

fn reference_sample(
    config: &SampleConfig,
    bridge: &Bridge,
    deadline: Instant,
) -> Result<([u64; 3], u128), reference_equity::OracleError> {
    use study_poker_engine::{cards::Card, combos::Combo};
    let c = |s| Card::parse(s).unwrap();
    let hero = Combo::new(c("As"), c("Kh")).unwrap();
    let villain = Combo::new(c("Qc"), c("Qd")).unwrap();
    // Includes fixed sample validation, deck exclusion, direct unranking, every
    // board validation/evaluation, counters, checkpoints and bounded progress IO.
    let start = Instant::now();
    checkpoint(bridge, deadline)?;
    validate_config(config).expect("validated fixed reference sample");
    let boards = reference_equity::ReferenceBoards::new(hero, villain)?.select(&config.ordinals)?;
    let mut counts = [0_u64; 3];
    for (i, board) in boards.into_iter().enumerate() {
        let outcome = reference_equity::oracle_outcome_checked(hero, villain, board, || {
            checkpoint(bridge, deadline)
        })?;
        let index = match outcome {
            std::cmp::Ordering::Greater => 0,
            std::cmp::Ordering::Less => 1,
            std::cmp::Ordering::Equal => 2,
        };
        counts[index] = counts[index]
            .checked_add(1)
            .expect("256-board bounded counts");
        if (i + 1) % 64 == 0 {
            println!("PE3_REF_PROGRESS processed={}", i + 1);
        }
    }
    checkpoint(bridge, deadline)?;
    assert_eq!(
        counts.iter().sum::<u64>(),
        256,
        "complete reference sample required"
    );
    assert_eq!(
        counts,
        [114, 142, 0],
        "Task 5A reference sample regression target"
    );
    checkpoint(bridge, deadline)?;
    Ok((counts, start.elapsed().as_nanos()))
}

const SYNTHETIC_FIXTURES: [&str; 10] = [
    "success",
    "guard",
    "badnonce",
    "cancel",
    "expired",
    "deadline",
    "uncooperative",
    "memory",
    "log",
    "gap",
];

#[test]
#[ignore = "retired Windows harness: synthetic execution is disabled"]
fn pe3_reference_supervisor_smoke() {
    reject_retired_execution();
    require_selection("pe3_reference_supervisor_smoke");
    require_windows();
    assert!(
        !std::env::vars_os().any(|(name, _)| name.to_string_lossy().starts_with("PE3")),
        "smoke requires no PE3 environment"
    );
    #[cfg(windows)]
    supervisor::smoke();
}

#[test]
#[ignore = "retired Windows harness: synthetic execution is disabled"]
fn pe3_reference_synthetic_child() {
    reject_retired_execution();
    require_selection("pe3_reference_synthetic_child");
    require_windows();
    require_no_production_authorization();
    assert_eq!(setting("PE3_REF_MODE"), "synthetic");
    assert!(
        setting("PE3_REF_AUTHORIZATION").is_empty() && setting("PE3_REF_PERMIT").is_empty(),
        "synthetic operation cannot carry a real grant"
    );
    let fixture = setting("PE3_REF_FIXTURE");
    assert!(SYNTHETIC_FIXTURES.contains(&fixture.as_str()));
    if fixture == "guard" {
        let source = "a".repeat(40);
        let attempt = "b".repeat(32);
        let mut guard = synthetic_guard(&source, &attempt);
        guard.authorization = "";
        validate_guard(&guard, &fixed_config())
            .expect("reference authorization required before work");
        unreachable!();
    }
    let bridge = connect();
    if fixture == "success" {
        println!("PE3_REF_SYNTHETIC_OK");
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
    let deadline = Instant::now() + bridge.remaining;
    let fallback = Instant::now() + Duration::from_secs(4);
    while Instant::now() < fallback {
        std::hint::black_box(&memory);
        if matches!(fixture.as_str(), "cancel" | "expired" | "deadline" | "gap") {
            match checkpoint(&bridge, deadline) {
                Err(reference_equity::OracleError::Cancelled) => {
                    println!(
                        "PE3_REF_SYNTHETIC_CANCELLED state={}",
                        bridge.state.load(Ordering::Relaxed)
                    );
                    std::process::exit(20);
                }
                Err(reference_equity::OracleError::DeadlineExceeded) => {
                    println!("PE3_REF_SYNTHETIC_DEADLINE");
                    std::process::exit(21);
                }
                _ => {}
            }
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("synthetic fallback expired without supervision");
}

#[cfg(windows)]
#[path = "support/pe3_reference_supervisor.rs"]
mod supervisor;

#[test]
fn bridge_rejects_stale_missing_zero_or_oversized_start_and_cancels_on_pipe_loss() {
    for bytes in [
        b"".as_slice(),
        b"START stale 50\n",
        b"START abc 0\n",
        b"START abc 101\n",
    ] {
        assert!(Bridge::start(std::io::Cursor::new(bytes.to_vec()), "abc".into(), 100).is_err());
    }
    let bridge = Bridge::start(
        std::io::Cursor::new(b"START abc 50\nCANCEL abc\n"),
        "abc".into(),
        100,
    )
    .unwrap();
    let until = Instant::now() + Duration::from_secs(1);
    while !bridge.cancelled.load(Ordering::Acquire) && Instant::now() < until {
        thread::yield_now();
    }
    assert!(bridge.cancelled.load(Ordering::Acquire));
    assert_eq!(bridge.state.load(Ordering::Relaxed), 1);
    let lost = Bridge::start(std::io::Cursor::new(b"START abc 50\n"), "abc".into(), 100).unwrap();
    let until = Instant::now() + Duration::from_secs(1);
    while !lost.cancelled.load(Ordering::Acquire) && Instant::now() < until {
        thread::yield_now();
    }
    assert!(lost.cancelled.load(Ordering::Acquire));
    assert_eq!(lost.state.load(Ordering::Relaxed), 2);
    assert_eq!(
        control_message("PING stale", "abc"),
        Err("invalid control message")
    );
}

#[test]
fn checkpoint_stops_before_work_between_players_and_before_publication() {
    use reference_equity::{OracleError, oracle_outcome_checked};
    use study_poker_engine::{cards::Card, combos::Combo};
    let c = |s| Card::parse(s).unwrap();
    let hero = Combo::new(c("As"), c("Qd")).unwrap();
    let villain = Combo::new(c("Ks"), c("Jd")).unwrap();
    let board = [c("2c"), c("4h"), c("7s"), c("9c"), c("Tc")];
    // Reuse Task 5A's first golden board only; never the calibration sample.
    for stop in 1..=3 {
        let mut calls = 0;
        assert_eq!(
            oracle_outcome_checked(hero, villain, board, || {
                calls += 1;
                if calls == stop {
                    Err(OracleError::DeadlineExceeded)
                } else {
                    Ok(())
                }
            }),
            Err(OracleError::DeadlineExceeded)
        );
        assert_eq!(calls, stop);
    }
    let mut calls = 0;
    assert_eq!(
        oracle_outcome_checked(hero, villain, board, || {
            calls += 1;
            Ok(())
        }),
        Ok(std::cmp::Ordering::Greater)
    );
    assert_eq!(calls, 3);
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
