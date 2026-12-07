//! Retired Windows full-reference supervisor; never linked into the library.
//!
//! Frozen historical coupling: retain complete-count validation and resource
//! ceilings while rejecting every process launch. Native process and permit
//! handling are discontinued; portable extraction is a separate authorized task.
// Dedicated reference copy of reviewed Windows ownership/capture/Git patterns.
// Production supervisor remains unchanged and is never imported by this module.
use std::ffi::c_void;
use std::io::{Read, Write};
use std::os::windows::{io::AsRawHandle, process::CommandExt};
use std::path::{Path, PathBuf};

fn correct_compiler(text: &str) -> bool {
    text.lines().any(|line| line == "release: 1.100.1")
        && text
            .lines()
            .any(|line| line == "host: x86_64-pc-windows-msvc")
}

#[test]
fn compiler_identity_requires_exact_release_and_msvc_host_lines() {
    assert!(correct_compiler(
        "rustc 1.100.1 (example)\nrelease: 1.100.1\nhost: x86_64-pc-windows-msvc\n"
    ));
    for text in [
        "release: 1.100.10\nhost: x86_64-pc-windows-msvc",
        "release: 1.100.1\nhost: x86_64-unknown-linux-gnu",
        "release: 1.100.1-nightly\nhost: x86_64-pc-windows-msvc",
    ] {
        assert!(!correct_compiler(text));
    }
}
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn validate_snapshot<'a>(
    inputs: &[(&'a str, &[u8])],
    read: impl Fn(&str) -> std::io::Result<Vec<u8>>,
) -> Result<(), &'a str> {
    for (path, expected) in inputs {
        if !read(path).is_ok_and(|bytes| bytes == *expected) {
            return Err(path);
        }
    }
    Ok(())
}
fn consume_once(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    if bytes.len() > 8192 {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .custom_flags(0x80000000)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

const BUILD_INPUTS: &[(&str, &[u8])] = &[
    ("Cargo.toml", include_bytes!("../../Cargo.toml")),
    ("Cargo.lock", include_bytes!("../../Cargo.lock")),
    (
        "rust-toolchain.toml",
        include_bytes!("../../rust-toolchain.toml"),
    ),
    ("src/lib.rs", include_bytes!("../../src/lib.rs")),
    ("src/cards.rs", include_bytes!("../../src/cards.rs")),
    ("src/combos.rs", include_bytes!("../../src/combos.rs")),
    ("src/evaluator.rs", include_bytes!("../../src/evaluator.rs")),
    ("src/equity.rs", include_bytes!("../../src/equity.rs")),
    ("src/ranges.rs", include_bytes!("../../src/ranges.rs")),
    (
        "tests/reference_full_supervised.rs",
        include_bytes!("../reference_full_supervised.rs"),
    ),
    (
        "tests/support/reference_equity.rs",
        include_bytes!("reference_equity.rs"),
    ),
    (
        "tests/support/reference_evaluator.rs",
        include_bytes!("reference_evaluator.rs"),
    ),
    (
        "tests/support/pe3_reference_full_supervisor.rs",
        include_bytes!("pe3_reference_full_supervisor.rs"),
    ),
];

fn snapshot() {
    validate_snapshot(BUILD_INPUTS, |p| {
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(p))
    })
    .expect("stale reference executable/source snapshot");
}
fn read_bounded(path: &Path) -> String {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .expect("reference permit file")
        .take(8193)
        .read_to_end(&mut bytes)
        .expect("read reference permit");
    assert!(bytes.len() <= 8192, "reference permit bound");
    String::from_utf8(bytes).expect("UTF8 reference permit")
}
fn consumed_path(source: &str, attempt: &str) -> PathBuf {
    assert!(
        super::hex_identity(source, 40) && super::hex_identity(attempt, 32),
        "bounded source/attempt storage key required"
    );
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("checkout parent")
        .join("pe3-reference-full-attempt-evidence")
        .join(format!(
            "{}-{}.consumed",
            source.to_ascii_lowercase(),
            attempt.to_ascii_lowercase()
        ))
}

#[test]
fn copied_permit_names_share_one_source_attempt_consumption_key() {
    let source = "a".repeat(40);
    let attempt = "b".repeat(32);
    // Arbitrary durable permit filenames must not supply distinct retry keys.
    let first = Path::new("C:/durable/owner-first.permit");
    let copied = Path::new("C:/durable/copy/renamed.permit");
    let key = |_path: &Path| consumed_path(&source, &attempt);
    assert_eq!(key(first), key(copied));
    assert_eq!(
        key(first),
        consumed_path(&source.to_ascii_uppercase(), &attempt.to_ascii_uppercase())
    );
    assert_ne!(key(first), consumed_path(&source, &"c".repeat(32)));
}
fn consumed_text(source: &str, attempt: &str, nonce: &str) -> String {
    format!("PE3_REF_FULL_CONSUMED_V1 source={source} attempt={attempt} nonce={nonce}\n")
}

struct Context {
    source: String,
    attempt: String,
    permit: PathBuf,
    config: super::FullConfig,
    limits: super::Limits,
}
enum Mode<'a> {
    Full(&'a Context),
    Synthetic(&'static str),
}

fn verify_report(
    report: &Report,
    context: &Context,
) -> Result<(super::Complete, u128), &'static str> {
    let l = context.limits;
    if report.fixture != "full"
        || report.attempts != 1
        || !report.reaped
        || report.exit_code != Some(0)
        || report.outcome != "success"
        || !report.ready
        || report.forced
        || !report.trigger.is_empty()
        || report.active_after_exit != 0
        || report.elapsed_ms > u128::from(l.hard_ms)
        || report.max_sample_gap_ms > u128::from(l.gap_ms)
        || report.memory_limit != l.memory
        || report.peak_working_set > l.memory
        || report.log_limit != l.output
        || report.output_bytes.saturating_add(65536) > l.output as u64
        || report.retained_bytes > l.output.saturating_sub(65536)
    {
        return Err("reference process, resource or cleanup failure");
    }
    if !super::ready_state(
        &report.output,
        report.child_pid,
        &report.nonce,
        "pe3_reference_full_child",
    )? {
        return Err("complete exact reference READY required");
    }
    // Only the strictly validated handshake line is removed from math records.
    let records = report
        .output
        .lines()
        .filter(|line| !line.contains("PE3_REF_FULL_READY"))
        .collect::<Vec<_>>()
        .join("\n");
    let result = super::validate_full(
        &records,
        &context.source,
        &context.attempt,
        report.elapsed_ms,
    )?;
    if result.1 > u128::from(l.cooperative_ms) * 1_000_000 {
        return Err("kernel exceeded configured cooperative deadline");
    }
    Ok(result)
}

#[test]
fn full_success_requires_exit_limits_complete_protocol_and_reaping() {
    let source = "a".repeat(40);
    let attempt = "b".repeat(32);
    let mut context = Context {
        source: source.clone(),
        attempt: attempt.clone(),
        permit: PathBuf::from("SYNTHETIC-NOT-A-PERMIT"),
        config: super::fixed_config(),
        limits: super::CEILINGS,
    };
    let report = || Report {
        fixture: "full".into(),
        attempts: 1,
        reaped: true,
        elapsed_ms: 10,
        max_sample_gap_ms: 20,
        retained_bytes: 400,
        log_limit: 1048576,
        exit_code: Some(0),
        outcome: "success".into(),
        ready: true,
        output: format!(
            "PE3_REF_FULL_READY=1:{}\n{}",
            "c".repeat(32),
            super::synthetic_full_text(&source, &attempt)
        ),
        forced: false,
        trigger: String::new(),
        child_pid: 1,
        nonce: "c".repeat(32),
        peak_working_set: 5000000,
        output_bytes: 400,
        cancellation_to_exit_ms: None,
        active_after_exit: 0,
        memory_limit: 536870912,
        termination_to_exit_ms: None,
    };
    assert!(verify_report(&report(), &context).is_ok());
    for i in 0..14 {
        let mut r = report();
        match i {
            0 => r.exit_code = Some(1),
            1 => r.ready = false,
            2 => r.reaped = false,
            3 => r.active_after_exit = 1,
            4 => r.forced = true,
            5 => r.trigger = "memory".into(),
            6 => r.attempts = 2,
            7 => r.elapsed_ms = 660001,
            8 => r.max_sample_gap_ms = 251,
            9 => r.peak_working_set = 536870913,
            10 => r.output_bytes = 1048577,
            11 => r.retained_bytes = 1048577,
            12 => r.output = "partial".into(),
            _ => r.fixture = "synthetic".into(),
        };
        assert!(verify_report(&r, &context).is_err(), "case {i}");
    }
    context.limits.cooperative_ms = 1;
    let mut late = report();
    late.output = late
        .output
        .replace("kernel_ns=1000000", "kernel_ns=2000000");
    assert!(
        verify_report(&late, &context).is_err(),
        "kernel must obey configured cooperative deadline"
    );
}

pub fn smoke() {
    super::reject_retired_execution();
    let _single = SingleRun::acquire();
    assert!(!std::env::vars_os().any(|(key, _)| key.to_string_lossy().starts_with("PE3")));
    for fixture in super::SYNTHETIC_FIXTURES {
        let result = run(Mode::Synthetic(fixture));
        assert_eq!(result.fixture, fixture);
        assert_eq!(result.attempts, 1);
        assert!(result.reaped);
        assert_eq!(result.active_after_exit, 0);
        assert!(result.elapsed_ms < 3000);
        assert!(result.retained_bytes <= result.log_limit);
        assert!(result.child_pid > 0 && result.peak_working_set > 0);
        assert!(
            !result.output.contains("PE3_REF_FULL_RESULT ")
                && !result.output.contains("PE3_REF_SAMPLE")
                && !result.output.contains("PE3_RESULT")
                && !result.output.contains("PE3_VERIFIED"),
            "synthetic child must not emit any real equity result"
        );
        if fixture != "gap" {
            assert!(result.max_sample_gap_ms <= 250);
        }
        if result.forced {
            assert!(result.termination_to_exit_ms.unwrap() < 250);
        }
        match fixture {
            "success" => {
                assert_eq!(result.outcome, "success");
                assert_eq!(result.exit_code, Some(0));
                assert!(result.ready);
                assert!(result.output.contains("PE3_REF_FULL_SYNTHETIC_OK"));
            }
            "guard" => {
                assert_ne!(result.exit_code, Some(0));
                assert!(!result.ready);
                assert!(result.output.contains("reference authorization required"));
            }
            "badnonce" => {
                assert_ne!(result.exit_code, Some(0));
                assert!(result.output.contains("invalid supervisor handshake"));
            }
            "cancel" => {
                assert_eq!(result.exit_code, Some(20));
                assert!(!result.forced);
                assert!(result.cancellation_to_exit_ms.unwrap() < 500);
            }
            "expired" => {
                assert_ne!(result.exit_code, Some(0));
                assert_eq!(result.trigger, "deadline");
            }
            "deadline" => {
                assert_eq!(result.exit_code, Some(21));
                assert!(!result.forced);
            }
            "uncooperative" => {
                assert!(result.forced);
                // Preserve the first stop reason: cooperative deadline fired
                // before the independent watchdog forcibly ended this child.
                assert_eq!(result.trigger, "deadline");
            }
            "memory" => {
                assert_eq!(result.trigger, "memory");
                assert!(result.peak_working_set > result.memory_limit);
            }
            "log" => {
                assert_eq!(result.trigger, "log");
                assert!(result.output_bytes > result.log_limit as u64);
            }
            "gap" => {
                assert_eq!(result.trigger, "monitor-gap");
                assert!(result.max_sample_gap_ms > 250);
            }
            _ => unreachable!(),
        }
        println!("PE3_REF_FULL_SYNTHETIC_REPORT {result:?}");
    }
}

pub fn full() {
    super::reject_retired_execution();
    let _single = SingleRun::acquire();
    super::require_no_production_authorization();
    let repo = env!("CARGO_MANIFEST_DIR");
    let source = git_metadata(repo, &["rev-parse", "HEAD"])
        .expect("reference Git HEAD")
        .trim()
        .to_string();
    let status = git_metadata(repo, &["status", "--porcelain"]).expect("reference Git status");
    require_clean_status(&status).expect("clean reference checkout required");
    snapshot();
    let compiler = Command::new("rustc")
        .arg("-Vv")
        .output()
        .expect("reference compiler check");
    let compiler_text = String::from_utf8_lossy(&compiler.stdout);
    assert!(
        compiler.status.success() && correct_compiler(&compiler_text),
        "Rust 1.100.1 MSVC required"
    );
    let config = super::config_from_env();
    let limits = super::limits_from_env();
    let attempt = super::setting("PE3_REF_FULL_ATTEMPT");
    let permit = std::fs::canonicalize(super::setting("PE3_REF_FULL_PERMIT"))
        .expect("external owner reference permit required");
    let root = std::fs::canonicalize(repo).unwrap();
    let temporary = std::fs::canonicalize(std::env::temp_dir()).unwrap();
    assert!(
        permit.is_file() && !permit.starts_with(&root) && !permit.starts_with(&temporary),
        "permit must be durable and outside checkout/temp"
    );
    super::validate_permit(&read_bounded(&permit), &source, &attempt)
        .expect("bound owner permit required");
    let marker = consumed_path(&source, &attempt);
    let store = std::fs::canonicalize(marker.parent().unwrap())
        .expect("pre-created durable reference attempt store required");
    assert!(
        !store.starts_with(&root) && !store.starts_with(&temporary),
        "attempt store must remain outside checkout/temp"
    );
    assert!(
        !consumed_path(&source, &attempt).exists(),
        "reference attempt already consumed; no retry"
    );
    super::validate_guard(
        &super::Guard {
            authorization: &super::setting("PE3_REF_FULL_AUTHORIZATION"),
            source: &source,
            reviewed: &super::setting("PE3_REF_FULL_REVIEWED_SHA"),
            status: &status,
            attempt: &attempt,
            permit_bound: true,
            release: !cfg!(debug_assertions),
            windows: true,
            limits,
        },
        &config,
    )
    .expect("reference guard rejected");
    let context = Context {
        source,
        attempt,
        permit,
        config,
        limits,
    };
    let report = run(Mode::Full(&context));
    println!("PE3_REF_FULL_RUN {report:?}");
    let (actual, ns) =
        verify_report(&report, &context).expect("complete supervised full reference required");
    // Retain the complete actual record before comparing historical production.
    println!(
        "{}",
        super::result_text(&context.source, &context.attempt, &actual, ns)
    );
    println!(
        "PE3_REF_FULL_HISTORICAL candidate=B W=730541 L=975909 T=5854 source={} attempt={}",
        context.source, context.attempt
    );
    assert_eq!(
        actual.counts,
        [730541, 975909, 5854],
        "completed independent reference differs from historical production; both records retained"
    );
    println!(
        "PE3_REF_FULL_COMPARISON matched=true source={} attempt={}",
        context.source, context.attempt
    );
}

pub fn child_attestation(source: &str, attempt: &str, nonce: &str) {
    super::reject_retired_execution();
    snapshot();
    let permit = std::fs::canonicalize(super::setting("PE3_REF_FULL_PERMIT"))
        .expect("parent permit required");
    super::validate_permit(&read_bounded(&permit), source, attempt).expect("child bound permit");
    assert_eq!(
        read_bounded(&consumed_path(source, attempt)),
        consumed_text(source, attempt, nonce),
        "parent consumed attempt/nonce binding"
    );
    assert!(
        verify_membership(nonce),
        "reference single-child Job membership required"
    );
}

#[test]
fn executable_snapshot_fails_on_missing_or_different_reference_sources() {
    let inputs = [("reference.rs", b"reviewed".as_slice())];
    assert_eq!(
        validate_snapshot(&inputs, |_| Ok(b"reviewed".to_vec())),
        Ok(())
    );
    assert_eq!(
        validate_snapshot(&inputs, |_| Ok(b"stale".to_vec())),
        Err("reference.rs")
    );
    assert_eq!(
        validate_snapshot(&inputs, |_| Err(std::io::ErrorKind::NotFound.into())),
        Err("reference.rs")
    );
}

#[test]
#[ignore = "retired Windows harness: permit consumption fixture is execution-disabled"]
fn durable_consumption_is_atomic_create_new_and_rejects_reuse() {
    super::reject_retired_execution();
    let path = std::env::temp_dir().join(format!(
        "pe3-ref-full-synthetic-consumption-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    assert!(consume_once(&path, b"SYNTHETIC TEST ONLY\n").is_ok());
    assert_eq!(std::fs::read(&path).unwrap(), b"SYNTHETIC TEST ONLY\n");
    assert_eq!(
        consume_once(&path, b"overwrite").unwrap_err().kind(),
        std::io::ErrorKind::AlreadyExists
    );
}

type Handle = *mut c_void;

#[repr(C)]
#[derive(Default)]
struct BasicLimits {
    process_time: i64,
    job_time: i64,
    flags: u32,
    minimum: usize,
    maximum: usize,
    active: u32,
    affinity: usize,
    priority: u32,
    scheduling: u32,
}

#[repr(C)]
#[derive(Default)]
struct ExtendedLimits {
    basic: BasicLimits,
    io: [u64; 6],
    process_memory: usize,
    job_memory: usize,
    peak_process_memory: usize,
    peak_job_memory: usize,
}

#[repr(C)]
#[derive(Default)]
struct MemoryCounters {
    size: u32,
    faults: u32,
    values: [usize; 8],
}

#[repr(C)]
#[derive(Default)]
struct Accounting {
    times: [i64; 4],
    faults: u32,
    total: u32,
    active: u32,
    terminated: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(attributes: Handle, name: *const u16) -> Handle;
    fn SetInformationJobObject(job: Handle, class: i32, info: *const c_void, length: u32) -> i32;
    fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
    fn QueryInformationJobObject(
        job: Handle,
        class: i32,
        info: *mut c_void,
        length: u32,
        returned: *mut u32,
    ) -> i32;
    fn TerminateJobObject(job: Handle, code: u32) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
    fn K32GetProcessMemoryInfo(process: Handle, counters: *mut MemoryCounters, size: u32) -> i32;
    fn CreateMutexW(attributes: Handle, owner: i32, name: *const u16) -> Handle;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn ReleaseMutex(handle: Handle) -> i32;
    fn OpenJobObjectW(access: u32, inherit: i32, name: *const u16) -> Handle;
    fn IsProcessInJob(process: Handle, job: Handle, member: *mut i32) -> i32;
    fn GetCurrentProcess() -> Handle;
}

fn checked(value: i32) {
    assert_ne!(
        value,
        0,
        "Windows API failed: {}",
        std::io::Error::last_os_error()
    );
}

struct Job(Handle);
// Windows job handles support concurrent queries/termination. Arc keeps the
// handle alive until the timer and process owner have both finished with it.
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

impl Job {
    fn new(nonce: &str) -> Self {
        let name = job_name(nonce);
        // SAFETY: default security, valid UTF-16 name; returned handle is owned.
        let handle = unsafe { CreateJobObjectW(std::ptr::null_mut(), name.as_ptr()) };
        assert!(!handle.is_null(), "CreateJobObject failed");
        let job = Self(handle);
        let mut limits = ExtendedLimits::default();
        limits.basic.flags = 0x2000 | 0x8; // KILL_ON_JOB_CLOSE | ACTIVE_PROCESS
        limits.basic.active = 1;
        // SAFETY: initialized repr(C) structure and matching size/class.
        checked(unsafe {
            SetInformationJobObject(
                handle,
                9,
                (&limits as *const ExtendedLimits).cast(),
                std::mem::size_of_val(&limits) as u32,
            )
        });
        job
    }
    fn assign(&self, child: &Child) {
        // SAFETY: both handles remain owned/live for the duration of the call.
        checked(unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle()) });
    }
    fn active(&self) -> u32 {
        let mut info = Accounting::default();
        // SAFETY: writable initialized repr(C) structure with matching size.
        checked(unsafe {
            QueryInformationJobObject(
                self.0,
                1,
                (&mut info as *mut Accounting).cast(),
                std::mem::size_of_val(&info) as u32,
                std::ptr::null_mut(),
            )
        });
        info.active
    }
    fn terminate(&self) {
        // SAFETY: Arc ownership keeps this job handle alive.
        checked(unsafe { TerminateJobObject(self.0, 124) });
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

struct SingleRun(Handle);
impl SingleRun {
    fn acquire() -> Self {
        let name: Vec<u16> = "Local\\TheStudyPe3EquitySupervisor\0"
            .encode_utf16()
            .collect();
        // SAFETY: valid nul-terminated UTF-16 name, default security attributes.
        let handle = unsafe { CreateMutexW(std::ptr::null_mut(), 0, name.as_ptr()) };
        assert!(!handle.is_null(), "CreateMutex failed");
        let result = Self(handle);
        // SAFETY: owned mutex handle; zero wait rejects concurrency.
        assert!(
            matches!(unsafe { WaitForSingleObject(handle, 0) }, 0 | 128),
            "another supervisor is active"
        );
        result
    }
}
impl Drop for SingleRun {
    fn drop(&mut self) {
        unsafe {
            ReleaseMutex(self.0);
            CloseHandle(self.0);
        }
    }
}

struct OwnedChild {
    child: Child,
    job: Arc<Job>,
}
impl Drop for OwnedChild {
    fn drop(&mut self) {
        // Always terminate our job and reap our child, including during panic.
        unsafe {
            TerminateJobObject(self.job.0, 124);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Watchdog {
    stop: Arc<(Mutex<bool>, Condvar)>,
    fired: Arc<AtomicBool>,
    fired_at: Arc<Mutex<Option<Instant>>>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Watchdog {
    fn arm(job: Arc<Job>, duration: Duration) -> Self {
        let stop = Arc::new((Mutex::new(false), Condvar::new()));
        let fired = Arc::new(AtomicBool::new(false));
        let fired_at = Arc::new(Mutex::new(None));
        let at = Arc::clone(&fired_at);
        let signal = Arc::clone(&stop);
        let did_fire = Arc::clone(&fired);
        let worker = thread::spawn(move || {
            let (lock, condition) = &*signal;
            let (stopped, _) = condition
                .wait_timeout_while(lock.lock().unwrap(), duration, |stop| !*stop)
                .unwrap();
            if !*stopped {
                *at.lock().unwrap() = Some(Instant::now());
                did_fire.store(true, Ordering::Release);
                job.terminate();
            }
        });
        Self {
            stop,
            fired,
            fired_at,
            worker: Some(worker),
        }
    }
}
impl Drop for Watchdog {
    fn drop(&mut self) {
        let (lock, condition) = &*self.stop;
        *lock.lock().unwrap() = true;
        condition.notify_all();
        if let Some(worker) = self.worker.take() {
            worker.join().expect("hard watchdog failed");
        }
    }
}

#[derive(Default)]
struct Capture {
    bytes: u64,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    error: bool,
}
fn capture(
    reader: impl Read + Send + 'static,
    output: Arc<Mutex<Capture>>,
    limit: usize,
    stderr: bool,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut reader = reader;
        let mut chunk = [0_u8; 512];
        loop {
            let count = match reader.read(&mut chunk) {
                Ok(0) => break,
                Ok(count) => count,
                Err(_) => {
                    output.lock().unwrap().error = true;
                    break;
                }
            };
            let mut data = output.lock().unwrap();
            data.bytes += count as u64;
            let keep = count.min(limit.saturating_sub(data.stdout.len() + data.stderr.len()));
            if stderr {
                data.stderr.extend_from_slice(&chunk[..keep]);
            } else {
                data.stdout.extend_from_slice(&chunk[..keep]);
            }
        }
    })
}

fn memory(child: &Child) -> (usize, usize) {
    let mut info = MemoryCounters {
        size: std::mem::size_of::<MemoryCounters>() as u32,
        ..Default::default()
    };
    // SAFETY: live child handle, writable PROCESS_MEMORY_COUNTERS and its size.
    checked(unsafe { K32GetProcessMemoryInfo(child.as_raw_handle(), &mut info, info.size) });
    (info.values[0], info.values[1])
}

fn send_control(writer: &mut impl Write, message: &str) -> bool {
    writeln!(writer, "{message}").is_ok()
}

struct Report {
    fixture: String,
    attempts: u32,
    reaped: bool,
    elapsed_ms: u128,
    max_sample_gap_ms: u128,
    retained_bytes: usize,
    log_limit: usize,
    exit_code: Option<i32>,
    outcome: String,
    ready: bool,
    output: String,
    forced: bool,
    trigger: String,
    child_pid: u32,
    nonce: String,
    peak_working_set: usize,
    output_bytes: u64,
    cancellation_to_exit_ms: Option<u128>,
    active_after_exit: u32,
    memory_limit: usize,
    termination_to_exit_ms: Option<u128>,
}

fn report_preview(output: &str) -> String {
    output.chars().take(2048).collect()
}

#[test]
fn diagnostics_cannot_reemit_an_entire_capped_child_log() {
    assert!(report_preview(&"x".repeat(5000)).len() <= 2048);
}

impl std::fmt::Debug for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Report")
            .field("fixture", &self.fixture)
            .field("attempts", &self.attempts)
            .field("reaped", &self.reaped)
            .field("elapsed_ms", &self.elapsed_ms)
            .field("max_sample_gap_ms", &self.max_sample_gap_ms)
            .field("retained_bytes", &self.retained_bytes)
            .field("log_limit", &self.log_limit)
            .field("exit_code", &self.exit_code)
            .field("outcome", &self.outcome)
            .field("ready", &self.ready)
            .field("output_preview", &report_preview(&self.output))
            .field("forced", &self.forced)
            .field("trigger", &self.trigger)
            .field("child_pid", &self.child_pid)
            .field("nonce", &self.nonce)
            .field("peak_working_set", &self.peak_working_set)
            .field("output_bytes", &self.output_bytes)
            .field("cancellation_to_exit_ms", &self.cancellation_to_exit_ms)
            .field("active_after_exit", &self.active_after_exit)
            .field("memory_limit", &self.memory_limit)
            .field("termination_to_exit_ms", &self.termination_to_exit_ms)
            .finish()
    }
}

fn job_name(nonce: &str) -> Vec<u16> {
    format!("Local\\TheStudyPe3RefFull-{nonce}\0")
        .encode_utf16()
        .collect()
}

pub fn verify_membership(nonce: &str) -> bool {
    let name = job_name(nonce);
    // SAFETY: valid UTF-16 name; query-only non-inheritable owned handle.
    let handle = unsafe { OpenJobObjectW(4, 0, name.as_ptr()) };
    if handle.is_null() {
        return false;
    }
    let job = Job(handle);
    let mut member = 0;
    let mut limits = ExtendedLimits::default();
    // SAFETY: valid current-process pseudo-handle, owned job and writable buffers.
    let valid = unsafe {
        IsProcessInJob(GetCurrentProcess(), job.0, &mut member) != 0
            && member != 0
            && QueryInformationJobObject(
                job.0,
                9,
                (&mut limits as *mut ExtendedLimits).cast(),
                std::mem::size_of_val(&limits) as u32,
                std::ptr::null_mut(),
            ) != 0
    };
    valid && limits.basic.flags & 0x2008 == 0x2008 && limits.basic.active == 1
}

fn git_safe_directory(repo: &str) -> String {
    format!("safe.directory={}", repo.replace('\\', "/"))
}

fn git_failure(repo: &str, args: &[&str], status: &str, stderr: &[u8]) -> String {
    // Retain at most 2 KiB of stderr; cap the entire diagnostic at 4 KiB,
    // including lossy UTF-8 replacement and command/working-directory context.
    let stderr = String::from_utf8_lossy(&stderr[..stderr.len().min(2048)]);
    let mut diagnostic = format!(
        "Git metadata failed: git -c {:?} {args:?}; cwd={repo:?}; status={status}; stderr={stderr}",
        git_safe_directory(repo)
    );
    let mut end = diagnostic.len().min(4096);
    while !diagnostic.is_char_boundary(end) {
        end -= 1;
    }
    diagnostic.truncate(end);
    diagnostic
}

fn read_git_stream(mut reader: impl Read, limit: usize) -> std::io::Result<(Vec<u8>, bool)> {
    let mut retained = Vec::new();
    let mut truncated = false;
    let mut chunk = [0_u8; 512];
    loop {
        let count = match reader.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        let keep = count.min(limit.saturating_sub(retained.len()));
        retained.extend_from_slice(&chunk[..keep]);
        truncated |= keep < count;
    }
    Ok((retained, truncated))
}

fn git_metadata(repo: &str, args: &[&str]) -> Result<String, String> {
    super::reject_retired_execution();
    let mut child = Command::new("git")
        .arg("-c")
        .arg(git_safe_directory(repo))
        .args(args)
        .current_dir(repo)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| git_failure(repo, args, "spawn failed", error.to_string().as_bytes()))?;
    let stdout = child.stdout.take().expect("redirected Git stdout");
    let stderr = child.stderr.take().expect("redirected Git stderr");
    let stdout = thread::spawn(move || read_git_stream(stdout, 4096));
    let stderr = thread::spawn(move || read_git_stream(stderr, 2048));
    let status = child.wait();
    if status.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    let stdout = stdout.join();
    let stderr = stderr.join();
    let status = status
        .map_err(|error| git_failure(repo, args, "wait failed", error.to_string().as_bytes()))?;
    let (stdout, stdout_truncated) = stdout
        .map_err(|_| git_failure(repo, args, &status.to_string(), b"stdout reader panicked"))?
        .map_err(|error| {
            git_failure(
                repo,
                args,
                &status.to_string(),
                error.to_string().as_bytes(),
            )
        })?;
    let (stderr, _) = stderr
        .map_err(|_| git_failure(repo, args, &status.to_string(), b"stderr reader panicked"))?
        .map_err(|error| {
            git_failure(
                repo,
                args,
                &status.to_string(),
                error.to_string().as_bytes(),
            )
        })?;
    git_metadata_result(
        repo,
        args,
        GitMetadataOutput {
            success: status.success(),
            status: status.to_string(),
            stdout,
            stderr,
            stdout_truncated,
        },
    )
}

fn require_clean_status(status: &str) -> Result<(), &'static str> {
    if status.trim().is_empty() {
        Ok(())
    } else {
        Err("reference full requires reviewed clean source identity")
    }
}

struct GitMetadataOutput {
    success: bool,
    status: String,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    stdout_truncated: bool,
}

fn git_metadata_result(
    repo: &str,
    args: &[&str],
    output: GitMetadataOutput,
) -> Result<String, String> {
    if !output.success {
        return Err(git_failure(repo, args, &output.status, &output.stderr));
    }
    if output.stdout_truncated {
        return Err(git_failure(
            repo,
            args,
            &output.status,
            b"stdout exceeded 4 KiB metadata limit",
        ));
    }
    String::from_utf8(output.stdout)
        .map_err(|_| git_failure(repo, args, &output.status, b"stdout is not valid UTF-8"))
}

fn run(mode: Mode<'_>) -> Report {
    super::reject_retired_execution();
    let (fixture, context) = match mode {
        Mode::Full(c) => ("full", Some(c)),
        Mode::Synthetic(f) => (f, None),
    };
    let full = context.is_some();
    let limits = if let Some(c) = context {
        c.limits
    } else {
        super::Limits {
            cooperative_ms: if fixture == "expired" {
                0
            } else if fixture == "deadline" {
                100
            } else {
                1000
            },
            hard_ms: 1800,
            memory: 512 * 1024 * 1024,
            output: if fixture == "log" { 256 } else { 16384 },
            gap_ms: 250,
        }
    };
    let (cooperative_ms, hard_ms, mut memory_limit, log_limit) = (
        limits.cooperative_ms,
        limits.hard_ms,
        limits.memory,
        limits.output,
    );
    let nonce = format!(
        "{:032x}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    // Reserve bounded parent diagnostics within the same full output budget.
    let diagnostic_allowance = if full { 64 * 1024 } else { 0 };
    let retained_limit = log_limit - diagnostic_allowance;
    let executable = std::env::current_exe().unwrap();
    let mut command = Command::new(executable);
    // Sanitize all PE3 variables; the parent supplies only this adapter's protocol.
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("PE3") {
            command.env_remove(key);
        }
    }
    command
        .args([
            if full {
                "pe3_reference_full_child"
            } else {
                "pe3_reference_full_synthetic_child"
            },
            "--ignored",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("PE3_REF_FULL_MODE", if full { "full" } else { "synthetic" })
        .env("PE3_REF_FULL_FIXTURE", fixture)
        .env("PE3_REF_FULL_NONCE", &nonce)
        .env(
            "PE3_REF_FULL_SUPERVISOR_PID",
            std::process::id().to_string(),
        )
        .env("PE3_REF_FULL_COOP_MS", cooperative_ms.to_string())
        .env("PE3_REF_FULL_HARD_MS", hard_ms.to_string())
        .env("PE3_REF_FULL_MEMORY_BYTES", memory_limit.to_string())
        .env("PE3_REF_FULL_LOG_BYTES", log_limit.to_string())
        .env("PE3_REF_FULL_GAP_MS", limits.gap_ms.to_string())
        .env("PE3_REF_FULL_TOOLCHAIN", "1.100.1");
    if let Some(c) = context {
        command
            .env("PE3_REF_FULL_AUTHORIZATION", super::AUTHORIZATION)
            .env("PE3_REF_FULL_SOURCE_SHA", &c.source)
            .env("PE3_REF_FULL_REVIEWED_SHA", &c.source)
            .env("PE3_REF_FULL_ATTEMPT", &c.attempt)
            .env("PE3_REF_FULL_PERMIT", &c.permit)
            .env("PE3_REF_FULL_PAIR", &c.config.pair)
            .env("PE3_REF_FULL_SELECTOR", &c.config.selector)
            .env("PE3_REF_FULL_COUNT", "1712304");
        // Single atomic durable consumption immediately before the sole spawn.
        consume_once(
            &consumed_path(&c.source, &c.attempt),
            consumed_text(&c.source, &c.attempt, &nonce).as_bytes(),
        )
        .expect("consume reference attempt once; never retry");
    }
    let job = Arc::new(Job::new(&nonce));
    let start = Instant::now(); // Compilation/metadata preparation are outside this clock.
    let mut owned = OwnedChild {
        child: command.spawn().expect("spawn dedicated test child"),
        job: Arc::clone(&job),
    };
    job.assign(&owned.child);
    assert_eq!(job.active(), 1, "single intended process must be assigned");
    let watchdog = Watchdog::arm(
        Arc::clone(&job),
        Duration::from_millis(hard_ms - 50).saturating_sub(start.elapsed()),
    );
    let output = Arc::new(Mutex::new(Capture::default()));
    let stdout = capture(
        owned.child.stdout.take().unwrap(),
        Arc::clone(&output),
        retained_limit,
        false,
    );
    let stderr = capture(
        owned.child.stderr.take().unwrap(),
        Arc::clone(&output),
        retained_limit,
        true,
    );
    let mut input = owned.child.stdin.take().unwrap();
    let pid = owned.child.id();
    let mut ready = false;
    let mut trigger = String::new();
    let mut cancellation = None;
    let mut peak = 0;
    let mut previous = start;
    let mut gap = Duration::ZERO;
    let mut pipe_closed = false;
    let mut control_forced = false;
    let mut control_forced_at = None;
    let exit;
    let mut gap_injected = false;
    loop {
        if fixture == "gap" && ready && !gap_injected {
            thread::sleep(Duration::from_millis(260));
            gap_injected = true;
        }
        let now = Instant::now();
        gap = gap.max(now.duration_since(previous));
        previous = now;
        let status = owned.child.try_wait().expect("child status monitor");
        // Exit can close stdin between try_wait and write. Allow one bounded
        // sample for exit status; a still-live child without IPC fails closed.
        if pipe_closed && status.is_none() {
            if trigger.is_empty() {
                trigger = "control-pipe".into();
            }
            job.terminate();
            control_forced = true;
            control_forced_at = Some(Instant::now());
        }
        let (observed_peak, _working) = memory(&owned.child);
        peak = peak.max(observed_peak);
        let data = output.lock().unwrap();
        let text = String::from_utf8_lossy(&data.stdout);
        let has_ready = match super::ready_state(
            &text,
            pid,
            &nonce,
            if full {
                "pe3_reference_full_child"
            } else {
                "pe3_reference_full_synthetic_child"
            },
        ) {
            Ok(ready) => ready,
            Err(_) => {
                if trigger.is_empty() {
                    trigger = "ready-protocol".into();
                }
                false
            }
        };
        let bytes = data.bytes;
        let reader_error = data.error;
        drop(data);
        if super::monitor_late(gap, limits.gap_ms) && trigger.is_empty() {
            trigger = "monitor-gap".into();
        }
        if reader_error && trigger.is_empty() {
            trigger = "output-monitor".into();
        }
        if !ready && has_ready && fixture == "memory" {
            memory_limit = peak + 1024 * 1024;
        }
        if trigger.is_empty() && peak > memory_limit {
            trigger = "memory".into();
        }
        if trigger.is_empty()
            && bytes.saturating_add(diagnostic_allowance as u64) > log_limit as u64
        {
            trigger = "log".into();
        }
        if !ready && has_ready && trigger.is_empty() && status.is_none() {
            let remaining = cooperative_ms.saturating_sub(start.elapsed().as_millis() as u64);
            let start_nonce = if fixture == "badnonce" {
                "stale"
            } else {
                &nonce
            };
            pipe_closed = !send_control(&mut input, &format!("START {start_nonce} {remaining}"));
            ready = true;
        }
        if trigger.is_empty()
            && fixture == "cancel"
            && ready
            && start.elapsed() >= Duration::from_millis(150)
        {
            trigger = "cancel".into();
        }
        if trigger.is_empty()
            && fixture != "deadline"
            && start.elapsed() >= Duration::from_millis(cooperative_ms)
        {
            trigger = "deadline".into();
        }
        // The deadline fixture deliberately leaves the kernel-side clock to expire.
        if status.is_none() && !pipe_closed {
            if !trigger.is_empty() && cancellation.is_none() {
                pipe_closed = !send_control(&mut input, &format!("CANCEL {nonce}"));
                cancellation = Some(Instant::now());
            } else if ready && trigger.is_empty() {
                pipe_closed = !send_control(&mut input, &format!("PING {nonce}"));
            }
        }
        if let Some(status) = status {
            exit = status;
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    let observed_exit = Instant::now();
    let elapsed = observed_exit.duration_since(start);
    let fired = Arc::clone(&watchdog.fired);
    let fired_at = Arc::clone(&watchdog.fired_at);
    drop(watchdog);
    let forced = control_forced || fired.load(Ordering::Acquire);
    drop(input);
    stdout.join().expect("stdout reader");
    stderr.join().expect("stderr reader");
    owned.child.wait().expect("reap child");
    // Windows can signal the process handle before job accounting removes it.
    // Bound that cleanup acknowledgement; never declare an orphan-free success
    // while the OS still reports an active member.
    let cleanup_deadline = Instant::now() + Duration::from_millis(250);
    let mut active_after_exit = job.active();
    while active_after_exit != 0 && Instant::now() < cleanup_deadline {
        thread::sleep(Duration::from_millis(5));
        active_after_exit = job.active();
    }
    assert_eq!(
        active_after_exit, 0,
        "job did not acknowledge complete child cleanup"
    );
    let data = output.lock().unwrap();
    if data.bytes.saturating_add(diagnostic_allowance as u64) > log_limit as u64
        && trigger.is_empty()
    {
        trigger = "log".into();
    }
    if exit.code() == Some(21) && trigger.is_empty() {
        trigger = "deadline".into();
    }
    if forced && trigger.is_empty() {
        trigger = "hard-timeout".into();
    }
    assert!(!data.error, "output monitor failed");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&data.stdout),
        String::from_utf8_lossy(&data.stderr)
    );
    let outcome = if forced {
        "forced"
    } else if exit.code() == Some(20) {
        "cancelled"
    } else if exit.code() == Some(21) {
        "deadline"
    } else if exit.success() && trigger.is_empty() && ready {
        "success"
    } else {
        "failed"
    };
    Report {
        fixture: fixture.into(),
        attempts: 1,
        reaped: true,
        elapsed_ms: elapsed.as_millis(),
        max_sample_gap_ms: gap.as_nanos().div_ceil(1_000_000),
        retained_bytes: data.stdout.len() + data.stderr.len(),
        log_limit,
        exit_code: exit.code(),
        outcome: outcome.into(),
        ready,
        output: text,
        forced,
        trigger,
        child_pid: pid,
        nonce,
        peak_working_set: peak,
        output_bytes: data.bytes,
        cancellation_to_exit_ms: cancellation
            .map(|at| elapsed.saturating_sub(at.duration_since(start)).as_millis()),
        active_after_exit,
        memory_limit,
        termination_to_exit_ms: control_forced_at
            .or(*fired_at.lock().unwrap())
            .map(|at| observed_exit.saturating_duration_since(at).as_millis()),
    }
}
