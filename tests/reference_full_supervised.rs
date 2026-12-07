//! Mathematical reference fixtures and historical Windows full reference adapter.
//!
//! The owner discontinued this process harness. All ignored entries reject
//! execution. Independent enumeration, complete counts, conservation, cancellation
//! and deadline regressions remain frozen in place because they share the adapter.
//! A separately authorized portable extraction must preserve these algorithms.
use std::io::{BufRead, BufReader, Read};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;
use std::time::Instant;

#[allow(dead_code)] // Shared test APIs also serve the Task 5A differential crate.
#[path = "support/reference_equity.rs"]
mod reference_equity;

const AUTHORIZATION: &str = "EXECUTE-ONE-PE3-FULL-REFERENCE-B";
const PAIR: &str = "As Kh|Qc Qd";
const DOMAIN: u64 = 1_712_304;
const SELECTOR: &str = "lex-full-v1";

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
    cooperative_ms: 600000,
    hard_ms: 660000,
    memory: 536870912,
    output: 1048576,
    gap_ms: 250,
};

#[derive(Clone)]
struct FullConfig {
    pair: String,
    selector: String,
    count: u64,
}
fn fixed_config() -> FullConfig {
    FullConfig {
        pair: PAIR.into(),
        selector: SELECTOR.into(),
        count: DOMAIN,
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

fn validate_config(config: &FullConfig) -> Result<(), &'static str> {
    if config.pair != PAIR || config.selector != SELECTOR || config.count != DOMAIN {
        return Err("incorrect full reference identity");
    }
    Ok(())
}
fn hex_identity(text: &str, len: usize) -> bool {
    text.len() == len && text.bytes().all(|b| b.is_ascii_hexdigit())
}
fn validate_guard(guard: &Guard<'_>, config: &FullConfig) -> Result<(), &'static str> {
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
        "PE3_REF_FULL_PERMIT_V1\ncheckout={}\nsource={source}\nattempt={attempt}\npair=As_Kh|Qc_Qd\nselector=lex-full-v1\ncount=1712304\n",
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
fn canonical(text: &str) -> Result<u64, &'static str> {
    let n = text.parse::<u64>().map_err(|_| "invalid integer")?;
    if text != n.to_string() {
        return Err("noncanonical integer");
    }
    Ok(n)
}
fn result_text(source: &str, attempt: &str, result: &Complete, ns: u128) -> String {
    let [w, l, t] = result.counts;
    let h = result.h2;
    let v = result.v2;
    let denominator = DOMAIN * 2;
    format!(
        "PE3_REF_FULL_RESULT candidate=B pair=As_Kh|Qc_Qd selector=lex-full-v1 count={DOMAIN} W={w} L={l} T={t} H2={h} V2={v} hero={h}/{denominator} villain={v}/{denominator} hero_equity={:.17} villain_equity={:.17} source={source} attempt={attempt} kernel_ns={ns} complete=true",
        h as f64 / denominator as f64,
        v as f64 / denominator as f64
    )
}
fn validate_full(
    text: &str,
    source: &str,
    attempt: &str,
    elapsed_ms: u128,
) -> Result<(Complete, u128), &'static str> {
    if !hex_identity(source, 40)
        || !hex_identity(attempt, 32)
        || text.len() > CEILINGS.output
        || text.contains("PE3_RESULT")
        || text.contains("PE3_VERIFIED")
        || text.contains("PE3_REF_SAMPLE")
    {
        return Err("not a full reference record");
    }
    let mut progress = Vec::new();
    let mut result = None;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("PE3_REF_FULL_PROGRESS processed=") {
            if result.is_some() {
                return Err("progress after result");
            }
            progress.push(canonical(value)?);
        } else if line.starts_with("PE3_REF_FULL_RESULT ") {
            if result.replace(line).is_some() {
                return Err("duplicate full result");
            }
        } else if line.contains("PE3_") {
            return Err("unknown reference record");
        }
    }
    let expected = (65536..DOMAIN)
        .step_by(65536)
        .chain(std::iter::once(DOMAIN))
        .collect::<Vec<_>>();
    if progress != expected {
        return Err("incomplete or nonmonotonic progress");
    }
    let line = result.ok_or("complete full result required")?;
    let fields = line.split(' ').collect::<Vec<_>>();
    if fields.len() != 18 {
        return Err("full result field count");
    }
    let read = |index: usize, prefix: &str| -> Result<u64, &'static str> {
        canonical(
            fields[index]
                .strip_prefix(prefix)
                .ok_or("missing full field")?,
        )
    };
    let counts = [read(5, "W=")?, read(6, "L=")?, read(7, "T=")?];
    let value = finish(counts, DOMAIN).map_err(|_| "full conservation failed")?;
    let raw_ns = fields[16]
        .strip_prefix("kernel_ns=")
        .ok_or("missing kernel time")?;
    let ns = raw_ns.parse::<u128>().map_err(|_| "invalid kernel time")?;
    if ns == 0
        || raw_ns != ns.to_string()
        || ns > u128::from(CEILINGS.cooperative_ms) * 1_000_000
        || ns >= elapsed_ms.saturating_add(1).saturating_mul(1_000_000)
    {
        return Err("kernel time outside supervised window");
    }
    if line != result_text(source, attempt, &value, ns) {
        return Err("noncanonical or corrupted full result");
    }
    Ok((value, ns))
}

fn synthetic_full_text(source: &str, attempt: &str) -> String {
    let mut text = String::new();
    for n in (65536..DOMAIN)
        .step_by(65536)
        .chain(std::iter::once(DOMAIN))
    {
        text.push_str(&format!("PE3_REF_FULL_PROGRESS processed={n}\n"));
    }
    text.push_str(&result_text(
        source,
        attempt,
        &finish([1, DOMAIN - 2, 1], DOMAIN).unwrap(),
        1000000,
    ));
    text.push('\n');
    text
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
            8 => guard.limits.hard_ms = 660001,
            9 => guard.limits.cooperative_ms = 600001,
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
        "pe3_reference_full_supervisor",
        "pe3_reference_full_child",
        "pe3_reference_full_supervisor_smoke",
        "pe3_reference_full_synthetic_child",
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
fn one_use_permit_is_bound_to_source_attempt_and_full_identity() {
    let source = "a".repeat(40);
    let attempt = "b".repeat(32);
    let text = format!(
        "PE3_REF_FULL_PERMIT_V1\ncheckout={}\nsource={source}\nattempt={attempt}\npair=As_Kh|Qc_Qd\nselector=lex-full-v1\ncount=1712304\n",
        env!("CARGO_MANIFEST_DIR").replace('\\', "/")
    );
    assert_eq!(validate_permit(&text, &source, &attempt), Ok(()));
    for changed in [
        text.replace("count=1712304", "count=1712303"),
        text.replace("candidate=B", "candidate=C") + "extra\n",
        text.replace(&source, &"c".repeat(40)),
        text.replace(&attempt, &"d".repeat(32)),
        text.repeat(2),
    ] {
        assert!(validate_permit(&changed, &source, &attempt).is_err());
    }
}

#[test]
fn monitoring_gap_includes_fractional_overrun() {
    assert!(!monitor_late(Duration::from_millis(250), 250));
    assert!(monitor_late(
        Duration::from_millis(250) + Duration::from_nanos(1),
        250
    ));
}

fn monitor_late(gap: Duration, limit: u64) -> bool {
    gap > Duration::from_millis(limit)
}

fn ready_state(output: &str, pid: u32, nonce: &str, entry: &str) -> Result<bool, &'static str> {
    let expected = format!("PE3_REF_FULL_READY={pid}:{nonce}");
    let prefix = format!("test {entry} ... ");
    let mut seen = false;
    for fragment in output.split_inclusive('\n') {
        if !fragment.contains("PE3_REF_FULL_READY") {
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
    let expected = format!("PE3_REF_FULL_READY=17:{nonce}");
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
        format!("PE3_REF_FULL_READY=18:{nonce}\n"),
        format!("PE3_REF_FULL_READY=17:{}\n", "b".repeat(32)),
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
    configured_number(&setting(name)).expect("explicit reference numeric configuration required")
}
fn configured_number(text: &str) -> Result<u64, &'static str> {
    canonical(text)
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
            name.starts_with("PE3") && !name.starts_with("PE3_REF_FULL_")
        }),
        "production PE3 environment forbidden in reference supervisor"
    );
}
fn config_from_env() -> FullConfig {
    let count = setting("PE3_REF_FULL_COUNT");
    assert_eq!(count, "1712304", "exact full count required");
    FullConfig {
        pair: setting("PE3_REF_FULL_PAIR"),
        selector: setting("PE3_REF_FULL_SELECTOR"),
        count: DOMAIN,
    }
}
fn limits_from_env() -> Limits {
    Limits {
        cooperative_ms: number("PE3_REF_FULL_COOP_MS"),
        hard_ms: number("PE3_REF_FULL_HARD_MS"),
        memory: usize::try_from(number("PE3_REF_FULL_MEMORY_BYTES")).unwrap(),
        output: usize::try_from(number("PE3_REF_FULL_LOG_BYTES")).unwrap(),
        gap_ms: number("PE3_REF_FULL_GAP_MS"),
    }
}
fn connect() -> Bridge {
    let nonce = setting("PE3_REF_FULL_NONCE");
    assert!(hex_identity(&nonce, 32), "reference nonce required");
    assert!(
        number("PE3_REF_FULL_SUPERVISOR_PID") > 0,
        "reference supervisor PID required"
    );
    #[cfg(windows)]
    assert!(
        supervisor::verify_membership(&nonce),
        "reference Job membership required before READY"
    );
    require_windows();
    println!("PE3_REF_FULL_READY={}:{}", std::process::id(), nonce);
    Bridge::start(std::io::stdin(), nonce, number("PE3_REF_FULL_COOP_MS"))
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
fn pe3_reference_full_supervisor() {
    reject_retired_execution();
    require_selection("pe3_reference_full_supervisor");
    assert_eq!(
        setting("PE3_REF_FULL_AUTHORIZATION"),
        AUTHORIZATION,
        "reference authorization required"
    );
    require_windows();
    #[cfg(windows)]
    supervisor::full();
}

#[test]
#[ignore = "retired Windows harness: genuine execution is disabled"]
fn pe3_reference_full_child() {
    reject_retired_execution();
    require_selection("pe3_reference_full_child");
    assert_eq!(
        setting("PE3_REF_FULL_AUTHORIZATION"),
        AUTHORIZATION,
        "reference authorization required"
    );
    require_no_production_authorization();
    require_windows();
    assert_eq!(setting("PE3_REF_FULL_MODE"), "full");
    assert_eq!(setting("PE3_REF_FULL_TOOLCHAIN"), "1.100.1");
    let config = config_from_env();
    let limits = limits_from_env();
    let source = setting("PE3_REF_FULL_SOURCE_SHA");
    let attempt = setting("PE3_REF_FULL_ATTEMPT");
    let nonce = setting("PE3_REF_FULL_NONCE");
    assert!(hex_identity(&nonce, 32));
    #[cfg(windows)]
    supervisor::child_attestation(&source, &attempt, &nonce);
    validate_guard(
        &Guard {
            authorization: &setting("PE3_REF_FULL_AUTHORIZATION"),
            source: &source,
            reviewed: &setting("PE3_REF_FULL_REVIEWED_SHA"),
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
    let start = Instant::now();
    let result = reference_full(&config, &bridge, deadline);
    match result {
        Ok(value) => {
            checkpoint(&bridge, deadline).expect("final publication checkpoint");
            println!(
                "{}",
                result_text(&source, &attempt, &value, start.elapsed().as_nanos())
            );
        }
        Err(reference_equity::OracleError::Cancelled) => std::process::exit(20),
        Err(reference_equity::OracleError::DeadlineExceeded) => std::process::exit(21),
        Err(error) => panic!("full reference error {error:?}"),
    }
}
#[derive(Debug, PartialEq, Eq)]
struct Complete {
    counts: [u64; 3],
    h2: u64,
    v2: u64,
}
fn finish(counts: [u64; 3], domain: u64) -> Result<Complete, reference_equity::OracleError> {
    use reference_equity::OracleError::ArithmeticOverflow as Error;
    if domain == 0
        || counts[0]
            .checked_add(counts[1])
            .and_then(|s| s.checked_add(counts[2]))
            != Some(domain)
    {
        return Err(Error);
    }
    let h2 = counts[0]
        .checked_mul(2)
        .and_then(|v| v.checked_add(counts[2]))
        .ok_or(Error)?;
    let v2 = counts[1]
        .checked_mul(2)
        .and_then(|v| v.checked_add(counts[2]))
        .ok_or(Error)?;
    if h2.checked_add(v2) != domain.checked_mul(2) || domain.checked_mul(2).is_none() {
        return Err(Error);
    }
    Ok(Complete { counts, h2, v2 })
}
// Ordinal ownership is internal: providers cannot reorder, duplicate, skip, or
// mark a prefix complete. The accumulator holds only three counters.
fn traverse(
    domain: u64,
    mut outcome: impl FnMut(u64) -> Result<std::cmp::Ordering, reference_equity::OracleError>,
    mut checkpoint: impl FnMut() -> Result<(), reference_equity::OracleError>,
    mut progress: impl FnMut(u64),
) -> Result<Complete, reference_equity::OracleError> {
    let mut counts = [0_u64; 3];
    for ordinal in 0..domain {
        checkpoint()?;
        let index = match outcome(ordinal)? {
            std::cmp::Ordering::Greater => 0,
            std::cmp::Ordering::Less => 1,
            std::cmp::Ordering::Equal => 2,
        };
        checkpoint()?;
        counts[index] = counts[index]
            .checked_add(1)
            .ok_or(reference_equity::OracleError::ArithmeticOverflow)?;
        let processed = ordinal
            .checked_add(1)
            .ok_or(reference_equity::OracleError::ArithmeticOverflow)?;
        if processed % 65536 == 0 || processed == domain {
            progress(processed);
        }
    }
    let result = finish(counts, domain)?;
    checkpoint()?;
    Ok(result)
}
fn reference_full(
    config: &FullConfig,
    bridge: &Bridge,
    deadline: Instant,
) -> Result<Complete, reference_equity::OracleError> {
    use study_poker_engine::{cards::Card, combos::Combo};
    checkpoint(bridge, deadline)?;
    validate_config(config).expect("fixed full reference identity");
    let c = |s| Card::parse(s).unwrap();
    let hero = Combo::new(c("As"), c("Kh")).unwrap();
    let villain = Combo::new(c("Qc"), c("Qd")).unwrap();
    let boards = reference_equity::ReferenceBoards::new(hero, villain)?;
    let domain = reference_equity::choose(boards.deck.len() as u64, 5)?;
    assert_eq!(domain, DOMAIN, "independently derived full cardinality");
    traverse(
        domain,
        |ordinal| {
            let board = boards.at_ordinal(ordinal)?;
            reference_equity::oracle_outcome_checked(hero, villain, board, || {
                checkpoint(bridge, deadline)
            })
        },
        || checkpoint(bridge, deadline),
        |n| println!("PE3_REF_FULL_PROGRESS processed={n}"),
    )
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
fn pe3_reference_full_supervisor_smoke() {
    reject_retired_execution();
    require_selection("pe3_reference_full_supervisor_smoke");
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
fn pe3_reference_full_synthetic_child() {
    reject_retired_execution();
    require_selection("pe3_reference_full_synthetic_child");
    require_windows();
    require_no_production_authorization();
    assert_eq!(setting("PE3_REF_FULL_MODE"), "synthetic");
    assert!(
        setting("PE3_REF_FULL_AUTHORIZATION").is_empty()
            && setting("PE3_REF_FULL_PERMIT").is_empty(),
        "synthetic operation cannot carry a real grant"
    );
    let fixture = setting("PE3_REF_FULL_FIXTURE");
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
        println!("PE3_REF_FULL_SYNTHETIC_OK");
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
                        "PE3_REF_FULL_SYNTHETIC_CANCELLED state={}",
                        bridge.state.load(Ordering::Relaxed)
                    );
                    std::process::exit(20);
                }
                Err(reference_equity::OracleError::DeadlineExceeded) => {
                    println!("PE3_REF_FULL_SYNTHETIC_DEADLINE");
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
#[path = "support/pe3_reference_full_supervisor.rs"]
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

use reference_equity::{OracleError, ReferenceBoards, choose, lex_indices};
use std::cmp::Ordering as Outcome;
#[test]
fn exact_small_domain_visits_each_ordinal_and_conserves_odd_ties() {
    let mut visited = Vec::new();
    let mut progress = Vec::new();
    let result = traverse(
        7,
        |ordinal| {
            visited.push(ordinal);
            Ok([Outcome::Greater, Outcome::Less, Outcome::Equal][ordinal as usize % 3])
        },
        || Ok(()),
        |n| progress.push(n),
    )
    .unwrap();
    assert_eq!(visited, (0..7).collect::<Vec<_>>());
    assert_eq!(progress, [7]);
    assert_eq!(
        result,
        Complete {
            counts: [3, 2, 2],
            h2: 8,
            v2: 6
        }
    );
    assert_eq!(
        finish([1, 1, 1], 3).unwrap(),
        Complete {
            counts: [1, 1, 1],
            h2: 3,
            v2: 3
        }
    );
}
#[test]
fn incomplete_overflow_and_interrupted_work_never_complete() {
    assert!(finish([1, 1, 0], 3).is_err());
    assert!(finish([u64::MAX, 1, 0], 3).is_err());
    for stop in 1..=7 {
        let mut calls = 0;
        let mut progress = Vec::new();
        assert!(
            traverse(
                3,
                |_| Ok(Outcome::Equal),
                || {
                    calls += 1;
                    if calls == stop {
                        Err(OracleError::Cancelled)
                    } else {
                        Ok(())
                    }
                },
                |n| progress.push(n)
            )
            .is_err()
        );
        assert!(progress.is_empty() || progress == [3]);
    }
}
#[test]
fn independent_unranking_has_complete_small_domain_and_exact_endpoints() {
    let mut expected = Vec::new();
    for a in 0..3 {
        for b in a + 1..4 {
            for c in b + 1..5 {
                for d in c + 1..6 {
                    for e in d + 1..7 {
                        expected.push(vec![a, b, c, d, e]);
                    }
                }
            }
        }
    }
    let actual = (0..21)
        .map(|n| lex_indices(7, 5, n).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(actual, expected);
    assert_eq!(choose(48, 5), Ok(DOMAIN));
    use study_poker_engine::{cards::Card, combos::Combo};
    let c = |s| Card::parse(s).unwrap();
    let hero = Combo::new(c("As"), c("Kh")).unwrap();
    let villain = Combo::new(c("Qc"), c("Qd")).unwrap();
    let boards = ReferenceBoards::new(hero, villain).unwrap();
    assert_eq!(boards.at_ordinal(0).unwrap().map(Card::id), [0, 1, 2, 3, 4]);
    assert_eq!(
        boards.at_ordinal(DOMAIN - 1).unwrap().map(Card::id),
        [45, 47, 48, 49, 50]
    );
    assert!(boards.at_ordinal(DOMAIN).is_err());
    assert!(ReferenceBoards::new(hero, hero).is_err());
}

#[test]
fn full_identity_and_protocol_require_completion_not_historical_counts() {
    let source = "a".repeat(40);
    let attempt = "b".repeat(32);
    assert_eq!(validate_config(&fixed_config()), Ok(()));
    for pair in ["Qc Qd|As Kh", "As Kh|As Qd", "Ac Ad|Ah As", ""] {
        let mut c = fixed_config();
        c.pair = pair.into();
        assert!(validate_config(&c).is_err());
    }
    let text = synthetic_full_text(&source, &attempt);
    assert_eq!(
        validate_full(&text, &source, &attempt, 10).map(|(_, ns)| ns),
        Ok(1000000)
    );
    for bad in [
        text.repeat(2),
        text.replace("complete=true", "complete=false"),
        text.replace("processed=131072", "processed=65536"),
        text.replace("PE3_REF_FULL_PROGRESS processed=1712304\n", ""),
        text.replace("W=1 ", "W=01 "),
        text.replace("H2=3 ", "H2=4 "),
        text.replace("kernel_ns=1000000", "kernel_ns=0"),
        text.replace(&source, &"c".repeat(40)),
        text.replace(&attempt, &"d".repeat(32)),
    ] {
        assert!(
            validate_full(&bad, &source, &attempt, 10).is_err(),
            "accepted {bad}"
        );
    }
}

#[test]
fn numeric_configuration_requires_explicit_canonical_unsigned_values() {
    assert_eq!(configured_number("600000"), Ok(600000));
    for value in [
        "",
        "+600000",
        "0600000",
        " 1",
        "-1",
        "1.0",
        "18446744073709551616",
    ] {
        assert!(configured_number(value).is_err(), "accepted {value}");
    }
}

#[test]
fn full_protocol_rejects_every_corrupt_numeric_identity_and_progress_field() {
    let source = "a".repeat(40);
    let attempt = "b".repeat(32);
    let text = synthetic_full_text(&source, &attempt);
    for (from, to) in [
        ("count=1712304", "count=256"),
        ("candidate=B", "candidate=C"),
        ("pair=As_Kh|Qc_Qd", "pair=Qc_Qd|As_Kh"),
        ("selector=lex-full-v1", "selector=lex-spread-v1"),
        ("L=1712302", "L=1712301"),
        ("T=1 ", "T=18446744073709551615 "),
        ("V2=3424605", "V2=3424604"),
        ("hero=3/3424608", "hero=4/3424608"),
        ("hero_equity=0.", "hero_equity=1."),
        ("processed=65536", "processed=+65536"),
        ("kernel_ns=1000000", "kernel_ns=01000000"),
        ("kernel_ns=1000000", "kernel_ns=11000000"),
    ] {
        assert!(
            validate_full(&text.replace(from, to), &source, &attempt, 10).is_err(),
            "accepted corruption {from}"
        );
    }
    for suffix in [
        "PE3_REF_SAMPLE fake\n",
        "PE3_VERIFIED fake\n",
        "PE3_REF_FULL_PROGRESS processed=1712304\n",
        "PE3_REF_FULL_UNKNOWN x\n",
    ] {
        assert!(validate_full(&(text.clone() + suffix), &source, &attempt, 10).is_err());
    }
    assert!(validate_full("", &source, &attempt, 10).is_err());
    assert_eq!(
        text.lines()
            .filter(|l| l.starts_with("PE3_REF_FULL_PROGRESS"))
            .count(),
        27
    );
    assert!(
        text.len() + 250 < 2048,
        "complete successful child preview fits bounded diagnostics"
    );
}

#[test]
fn checkpoint_rejects_expired_deadline_and_cancellation_before_publication() {
    let bridge = Bridge {
        cancelled: Arc::new(AtomicBool::new(false)),
        state: Arc::new(AtomicU8::new(0)),
        stopped: Arc::new(AtomicBool::new(false)),
        remaining: Duration::from_millis(1),
    };
    assert_eq!(
        checkpoint(&bridge, Instant::now()),
        Err(OracleError::DeadlineExceeded)
    );
    bridge.cancelled.store(true, Ordering::Release);
    assert_eq!(
        checkpoint(&bridge, Instant::now() + Duration::from_secs(1)),
        Err(OracleError::Cancelled)
    );
    let mut calls = 0;
    assert_eq!(
        traverse(
            1,
            |_| Ok(Outcome::Equal),
            || {
                calls += 1;
                if calls == 3 {
                    Err(OracleError::DeadlineExceeded)
                } else {
                    Ok(())
                }
            },
            |_| {}
        ),
        Err(OracleError::DeadlineExceeded)
    );
    assert_eq!(calls, 3);
}
