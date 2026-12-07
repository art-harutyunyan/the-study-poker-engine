//! Retired Windows supervisor; never linked into the library.
//!
//! Frozen historical coupling: result parsers and conservation regressions share
//! this module with native process handling. All launch paths reject execution.
//! Portable bounded public-range verification requires a separate extraction task.
use std::ffi::c_void;
use std::io::{Read, Write};
use std::os::windows::{io::AsRawHandle, process::CommandExt};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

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

fn monitor_late(gap: Duration) -> bool {
    gap > Duration::from_millis(250)
}

fn validate_snapshot<'a>(
    inputs: &[(&'a str, &[u8])],
    read: impl Fn(&str) -> std::io::Result<Vec<u8>>,
) -> Result<(), &'a str> {
    for (path, expected) in inputs {
        if !read(path).is_ok_and(|actual| actual == *expected) {
            return Err(path);
        }
    }
    Ok(())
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
        "tests/equity_supervised.rs",
        include_bytes!("../equity_supervised.rs"),
    ),
    (
        "tests/support/pe3_supervisor.rs",
        include_bytes!("pe3_supervisor.rs"),
    ),
];

#[test]
fn monitor_rejects_even_submillisecond_overrun_of_the_250ms_limit() {
    assert!(!monitor_late(Duration::from_millis(250)));
    assert!(monitor_late(
        Duration::from_millis(250) + Duration::from_nanos(1)
    ));
}

#[test]
fn stale_or_missing_build_inputs_cannot_be_attributed_to_current_head() {
    let inputs: [(&str, &[u8]); 2] = [
        ("kernel.rs", b"reviewed kernel"),
        ("supervisor.rs", b"reviewed supervisor"),
    ];
    assert_eq!(
        validate_snapshot(&inputs, |name| Ok(inputs
            .iter()
            .find(|(path, _)| *path == name)
            .unwrap()
            .1
            .to_vec())),
        Ok(())
    );
    assert_eq!(
        validate_snapshot(&inputs, |_| Ok(b"stale binary source".to_vec())),
        Err("kernel.rs")
    );
    assert_eq!(
        validate_snapshot(&inputs, |_| Err(std::io::ErrorKind::NotFound.into())),
        Err("kernel.rs")
    );
}

#[test]
fn child_exit_closing_stdin_is_handled_without_a_supervisor_panic() {
    struct Closed;
    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    assert!(!send_control(&mut Closed, "PING nonce"));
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
    child_nonce: String,
    child_entry: String,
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
            .field("peak_working_set", &self.peak_working_set)
            .field("output_bytes", &self.output_bytes)
            .field("cancellation_to_exit_ms", &self.cancellation_to_exit_ms)
            .field("active_after_exit", &self.active_after_exit)
            .field("memory_limit", &self.memory_limit)
            .field("termination_to_exit_ms", &self.termination_to_exit_ms)
            .finish()
    }
}

fn ready_state(
    output: &[u8],
    pid: u32,
    nonce: &str,
    entry: &str,
    eof: bool,
) -> Result<bool, &'static str> {
    // Parse the already capped capture in place: no stream buffer or per-line
    // allocation. Only the actual launched libtest entry may prefix the token.
    if output.len() > 1024 * 1024
        || pid == 0
        || nonce.len() != 32
        || !nonce.bytes().all(|b| b.is_ascii_hexdigit())
        || !matches!(
            entry,
            "pe3_exact_acad_ahas"
                | "pe3_exact_candidate"
                | "pe3_supervised_smoke"
                | "pe3_public_range_child"
        )
    {
        return Err("invalid READY context or capture size");
    }
    let expected = format!("PE3_READY={pid}:{nonce}");
    let prefix = format!("test {entry} ... ");
    let mut seen = false;
    for fragment in output.split_inclusive(|byte| *byte == b'\n') {
        let complete = fragment.ends_with(b"\n");
        let line = fragment.strip_suffix(b"\n").unwrap_or(fragment);
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let token = line.strip_prefix(prefix.as_bytes()).unwrap_or(line);
        let partial_token =
            !complete && !token.is_empty() && expected.as_bytes().starts_with(token);
        // PE3_REA already identifies READY rather than RESULT. Treat even a
        // truncated/malformed marker as protocol data, wherever it is embedded.
        let has_marker = fragment
            .windows(b"PE3_REA".len())
            .any(|part| part == b"PE3_REA");
        // A partial PE3_RE could still become PE3_RESULT. Wait while live,
        // but never accept an ambiguous truncated protocol prefix at EOF.
        if partial_token && !has_marker {
            return if eof {
                Err("unterminated READY prefix")
            } else {
                Ok(false)
            };
        }
        if !has_marker {
            continue;
        }
        if seen {
            return Err("duplicate READY record");
        }
        if !complete {
            if !eof && expected.as_bytes().starts_with(token) {
                return Ok(false);
            }
            return Err("unterminated or malformed READY record");
        }
        if token != expected.as_bytes() {
            return Err("malformed or stale READY record");
        }
        seen = true;
    }
    Ok(seen)
}

#[test]
fn ready_protocol_accepts_only_standalone_or_the_selected_libtest_entry() {
    let nonce = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let record = "PE3_READY=17:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n";
    for entry in [
        "pe3_exact_acad_ahas",
        "pe3_exact_candidate",
        "pe3_supervised_smoke",
    ] {
        for output in [
            record.to_owned(),
            format!("\nrunning 1 test\ntest {entry} ... {record}ok\n"),
            record.replace('\n', "\r\n"),
        ] {
            assert_eq!(
                ready_state(output.as_bytes(), 17, nonce, entry, true),
                Ok(true)
            );
        }
        let other = format!("test wrong_entry ... {record}");
        assert!(ready_state(other.as_bytes(), 17, nonce, entry, false).is_err());
    }
    assert!(ready_state(record.as_bytes(), 17, nonce, "arbitrary", true).is_err());
}

#[test]
fn ready_protocol_waits_for_delayed_newline_but_rejects_unterminated_at_exit() {
    let nonce = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let record = "test pe3_exact_candidate ... PE3_READY=17:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\r\n";
    for end in 0..record.len() {
        let partial = &record.as_bytes()[..end];
        assert_eq!(
            ready_state(partial, 17, nonce, "pe3_exact_candidate", false),
            Ok(false)
        );
    }
    assert_eq!(
        ready_state(record.as_bytes(), 17, nonce, "pe3_exact_candidate", false),
        Ok(true)
    );
    for partial in [
        "PE3_READY=17:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "PE3_READY=17:aaa",
        "PE3_READY=",
    ] {
        assert!(ready_state(partial.as_bytes(), 17, nonce, "pe3_exact_candidate", true).is_err());
    }
}

#[test]
fn ready_protocol_rejects_wrong_identity_embedded_malformed_and_duplicate_records() {
    let nonce = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let record = "PE3_READY=17:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n";
    for bad in [
        record.replace("=17:", "=18:"),
        record.replace(nonce, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        record.replace("=17:", "=017:"),
        record.replace("READY=", "READY ="),
        format!("arbitrary {record}"),
        format!(" {record}"),
        record.replace('\n', "suffix\n"),
        record.replace('\n', " \n"),
        record.replace('\n', "\r\r\n"),
        format!("{record}{record}"),
        format!("{record}late arbitrary {record}"),
        format!("{record}PE3_READY=17:aaa"),
        "PE3_READY\n".into(),
    ] {
        assert!(
            ready_state(bad.as_bytes(), 17, nonce, "pe3_exact_candidate", false).is_err(),
            "accepted {bad:?}"
        );
    }
}

#[test]
fn ready_protocol_does_not_mistake_a_split_result_prefix_for_a_duplicate() {
    let nonce = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let ready = "PE3_READY=17:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n";
    let result = "PE3_RESULT W=1\n";
    for end in 1..=result.len() {
        let output = format!("{ready}{}", &result[..end]);
        assert!(ready_state(output.as_bytes(), 17, nonce, "pe3_exact_candidate", false).is_ok());
    }
    assert!(
        ready_state(
            format!("{ready}PE3_RE").as_bytes(),
            17,
            nonce,
            "pe3_exact_candidate",
            true
        )
        .is_err()
    );
}

#[test]
fn ready_protocol_bounds_capture_and_rejects_invalid_context_and_record_bytes() {
    let nonce = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let record = b"PE3_READY=17:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n";
    assert!(ready_state(record, 0, nonce, "pe3_exact_candidate", true).is_err());
    assert!(ready_state(record, 17, "bad", "pe3_exact_candidate", true).is_err());
    assert!(
        ready_state(
            &vec![b'x'; 1024 * 1024 + 1],
            17,
            nonce,
            "pe3_exact_candidate",
            true
        )
        .is_err()
    );
    assert!(
        ready_state(
            b"PE3_READY=17:\xff\n",
            17,
            nonce,
            "pe3_exact_candidate",
            true
        )
        .is_err()
    );
}

#[test]
fn ready_protocol_late_corruption_cannot_receive_verified_success() {
    let candidate = super::Candidate::B;
    let record = "PE3_RESULT W=1712304 L=0 T=0 N=1712304 H2=3424608 V2=0 Hero=1 Villain=0";
    let ready = "PE3_READY=1:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n";
    for tail in [
        ready,
        "prefix PE3_READY=1:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n",
        "PE3_READY=1:aaa",
    ] {
        let mut report = synthetic_measurement(candidate, record);
        assert!(measurement_verification(candidate, &"a".repeat(40), &report).is_ok());
        report.output.push_str(tail);
        assert!(measurement_verification(candidate, &"a".repeat(40), &report).is_err());
    }
}

#[test]
fn ready_protocol_rejects_complete_truncated_markers_including_late_corruption() {
    let nonce = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    for malformed in [
        "PE3_REA\n",
        "PE3_READ\n",
        "PE3_READ=17:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n",
        "test pe3_exact_candidate ... PE3_READ\n",
        "arbitrary PE3_READ\n",
    ] {
        assert!(
            ready_state(
                malformed.as_bytes(),
                17,
                nonce,
                "pe3_exact_candidate",
                false
            )
            .is_err()
        );
        let mut report = synthetic_measurement(
            super::Candidate::B,
            "PE3_RESULT W=1712304 L=0 T=0 N=1712304 H2=3424608 V2=0 Hero=1 Villain=0",
        );
        report.output.push_str(malformed);
        assert!(measurement_verification(super::Candidate::B, &"a".repeat(40), &report).is_err());
    }
}

#[derive(Clone, Copy)]
enum Workload {
    Fixed {
        candidate: super::Candidate,
        legacy: bool,
    },
    PublicRange,
}

impl Workload {
    fn child_entry(self, fixture: &str) -> &'static str {
        match self {
            Self::PublicRange => {
                assert_eq!(
                    fixture, "full",
                    "real range mode cannot be a synthetic fixture"
                );
                "pe3_public_range_child"
            }
            Self::Fixed { legacy, .. }
                if (fixture == "full" && !legacy) || matches!(fixture, "guard-b" | "guard-c") =>
            {
                "pe3_exact_candidate"
            }
            Self::Fixed { .. } if fixture == "full" || fixture == "guard" => "pe3_exact_acad_ahas",
            Self::Fixed { .. } => "pe3_supervised_smoke",
        }
    }

    fn authorization(self) -> &'static str {
        match self {
            Self::Fixed { candidate, .. } => candidate.authorization(),
            Self::PublicRange => super::PUBLIC_RANGE_AUTHORIZATION,
        }
    }
}

fn parse_public_range_result(
    source: &str,
    output: &str,
) -> Result<super::PublicRangeCompletion, &'static str> {
    reviewed_checkout(source, source, "")?;
    if output.len() > 1048576 {
        return Err("range result capture exceeds limit");
    }
    let mut record = None;
    for fragment in output.split_inclusive('\n') {
        if fragment.contains("PE3_RESULT")
            || fragment.contains("PE3_MEASUREMENT")
            || fragment.contains("PE3_VERIFIED")
        {
            return Err("fixed-pair records cannot certify a range result");
        }
        if !fragment.contains("PE3_RANGE") {
            continue;
        }
        if record.is_some() || !fragment.ends_with('\n') {
            return Err("exactly one complete range result required");
        }
        let line = fragment
            .strip_suffix('\n')
            .unwrap()
            .strip_suffix('\r')
            .unwrap_or(fragment.strip_suffix('\n').unwrap());
        if !line.starts_with("PE3_RANGE_RESULT ") {
            return Err("malformed or embedded range result");
        }
        record = Some(line);
    }
    let record = record.ok_or("range result missing")?;
    let fields: Vec<_> = record.split(' ').collect();
    if fields.len() != 10
        || fields[1] != format!("input={}", super::PUBLIC_RANGE_INPUT)
        || fields[2] != format!("source={source}")
        || fields[3] != "compatible=1"
        || fields[4] != "completed=1"
        || fields[8] != "complete=true"
        || fields[9] != "status=success"
    {
        return Err("range input, source or completion mismatch");
    }
    let hero = fields[5]
        .strip_prefix("Hero=")
        .ok_or("Hero equity missing")?
        .parse::<f64>()
        .map_err(|_| "invalid Hero equity")?;
    let villain = fields[6]
        .strip_prefix("Villain=")
        .ok_or("Villain equity missing")?
        .parse::<f64>()
        .map_err(|_| "invalid Villain equity")?;
    let time = fields[7]
        .strip_prefix("kernel_ns=")
        .ok_or("range timing missing")?;
    if time.is_empty() || !time.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid range timing");
    }
    let result = super::PublicRangeCompletion {
        compatible: 1,
        completed: 1,
        hero,
        villain,
        kernel_ns: time.parse::<u128>().map_err(|_| "invalid range timing")?,
    };
    super::validate_public_range_completion(&result)?;
    Ok(result)
}

fn public_range_verification(source: &str, report: &Report) -> Result<String, &'static str> {
    if report.child_entry != "pe3_public_range_child" {
        return Err("dedicated range child required");
    }
    validate_complete_report(source, report)?;
    let result = parse_public_range_result(source, &report.output)?;
    if result.kernel_ns >= (report.elapsed_ms + 1) * 1_000_000 {
        return Err("range timing outside supervised window");
    }
    // Historical expectations are used only after validating actual completion.
    if (result.hero - 1466936.0 / 3424608.0).abs() > super::NORMALIZATION_TOLERANCE
        || (result.villain - 1957672.0 / 3424608.0).abs() > super::NORMALIZATION_TOLERANCE
    {
        return Err("historical B range equity mismatch");
    }
    Ok(format!(
        "PE3_RANGE_VERIFIED {}",
        report
            .output
            .lines()
            .find(|line| line.starts_with("PE3_RANGE_RESULT "))
            .unwrap()
    ))
}

fn synthetic_public_range_record() -> String {
    "PE3_RANGE_RESULT input=As_Kh|Qc_Qd:3.0,As_Ac:10.0,2c_3d:0.0|max=1 source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa compatible=1 completed=1 Hero=0.42835150767620706 Villain=0.571648492323793 kernel_ns=1000000 complete=true status=success\n".into()
}

fn synthetic_public_range_report() -> Report {
    let mut report = synthetic_measurement(super::Candidate::B, "");
    report.child_entry = "pe3_public_range_child".into();
    report.output = format!(
        "test pe3_public_range_child ... PE3_READY=1:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n{}",
        synthetic_public_range_record()
    );
    report
}

#[test]
fn public_range_launch_and_ready_are_bound_to_the_dedicated_child() {
    let workload = Workload::PublicRange;
    assert_eq!(workload.child_entry("full"), "pe3_public_range_child");
    assert_eq!(workload.authorization(), "EXECUTE-ONE-PE3-PUBLIC-RANGE-B");
    let nonce = "a".repeat(32);
    let ready = "test pe3_public_range_child ... PE3_READY=1:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n";
    assert_eq!(
        ready_state(
            ready.as_bytes(),
            1,
            &nonce,
            workload.child_entry("full"),
            true
        ),
        Ok(true)
    );
    assert!(ready_state(ready.as_bytes(), 1, &nonce, "pe3_exact_candidate", true).is_err());
    for candidate in [
        super::Candidate::A,
        super::Candidate::B,
        super::Candidate::C,
        super::Candidate::BR,
    ] {
        let fixed = Workload::Fixed {
            candidate,
            legacy: false,
        };
        assert_eq!(fixed.child_entry("full"), "pe3_exact_candidate");
        assert_eq!(fixed.authorization(), candidate.authorization());
        assert_ne!(fixed.authorization(), workload.authorization());
    }
}

#[test]
fn public_range_protocol_requires_one_complete_exact_record_before_comparison() {
    let source = "a".repeat(40);
    let valid = synthetic_public_range_record();
    assert!(parse_public_range_result(&source, &valid).is_ok());
    // Conserved synthetic shares are structurally valid but fail the later B comparison.
    let other_equity = valid.replace(
        "Hero=0.42835150767620706 Villain=0.571648492323793",
        "Hero=0.25 Villain=0.75",
    );
    assert!(parse_public_range_result(&source, &other_equity).is_ok());
    let mut report = synthetic_public_range_report();
    report.output = report.output.replace(&valid, &other_equity);
    assert_eq!(
        public_range_verification(&source, &report).err(),
        Some("historical B range equity mismatch")
    );
    for bad in [
        String::new(),
        valid.trim_end().into(),
        format!("{valid}{valid}"),
        format!("arbitrary {valid}"),
        format!("{valid}PE3_RANGE_RESUL\n"),
        valid.replace(&source, &"b".repeat(40)),
        valid.replace("Qc_Qd:3.0", "Qc_Qd:4.0"),
        valid.replace("compatible=1", "compatible=2"),
        valid.replace("completed=1", "completed=0"),
        valid.replace("complete=true", "complete=false"),
        valid.replace("status=success", "status=cancelled"),
        valid.replace("Hero=0.42835150767620706", "Hero=NaN"),
        valid.replace("Villain=0.571648492323793", "Villain=1.5"),
        valid.replace("kernel_ns=1000000", "kernel_ns=0"),
        valid.replace("kernel_ns=1000000", "kernel_ns=-1"),
        format!("{valid}PE3_RESULT W=1\n"),
    ] {
        assert!(
            parse_public_range_result(&source, &bad).is_err(),
            "accepted {bad}"
        );
    }
}

#[test]
fn public_range_verification_requires_success_identity_limits_ready_and_cleanup() {
    let source = "a".repeat(40);
    let valid = synthetic_public_range_report();
    assert!(
        public_range_verification(&source, &valid)
            .unwrap()
            .starts_with("PE3_RANGE_VERIFIED PE3_RANGE_RESULT ")
    );
    for defect in 0..20 {
        let mut r = synthetic_public_range_report();
        match defect {
            0 => r.outcome = "cancelled".into(),
            1 => r.exit_code = Some(21),
            2 => r.reaped = false,
            3 => r.active_after_exit = 1,
            4 => r.attempts = 2,
            5 => r.trigger = "deadline".into(),
            6 => r.forced = true,
            7 => r.ready = false,
            8 => r.child_pid = 2,
            9 => r.child_nonce = "b".repeat(32),
            10 => r.child_entry = "pe3_exact_candidate".into(),
            11 => r.max_sample_gap_ms = 251,
            12 => r.elapsed_ms = 120001,
            13 => r.peak_working_set = 536870913,
            14 => r.memory_limit = 536870913,
            15 => r.output_bytes = 1048577,
            16 => r.log_limit = 1048577,
            17 => r
                .output
                .push_str("PE3_READY=1:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n"),
            18 => r.output.push_str("PE3_READ\n"),
            _ => r.output = r.output.replace("kernel_ns=1000000", "kernel_ns=11000000"),
        }
        assert!(
            public_range_verification(&source, &r).is_err(),
            "accepted defect {defect}"
        );
    }
    assert!(measurement_verification(super::Candidate::B, &source, &valid).is_err());
    let fixed = synthetic_measurement(
        super::Candidate::B,
        "PE3_RESULT W=1712304 L=0 T=0 N=1712304 H2=3424608 V2=0 Hero=1 Villain=0",
    );
    assert!(measurement_verification(super::Candidate::B, &source, &fixed).is_ok());
    assert!(public_range_verification(&source, &fixed).is_err());
}

fn run(fixture: &str, source: Option<&str>) -> Report {
    let candidate = match fixture {
        "guard-b" => super::Candidate::B,
        "guard-c" => super::Candidate::C,
        _ => super::Candidate::A,
    };
    run_selected(fixture, source, candidate, true)
}

fn run_selected(
    fixture: &str,
    source: Option<&str>,
    candidate: super::Candidate,
    legacy: bool,
) -> Report {
    run_workload(fixture, source, Workload::Fixed { candidate, legacy })
}

fn run_workload(fixture: &str, source: Option<&str>, workload: Workload) -> Report {
    super::reject_retired_execution();
    let full = fixture == "full";
    let (cooperative_ms, hard_ms, mut memory_limit, log_limit) = if full {
        (115000_u64, 120000_u64, 512 * 1024 * 1024, 1024 * 1024)
    } else {
        (
            if fixture == "expired" {
                0
            } else if fixture == "uncooperative" {
                250
            } else {
                1000
            },
            1800,
            512 * 1024 * 1024,
            if fixture == "log" { 256 } else { 16384 },
        )
    };
    let nonce = format!(
        "{:032x}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    // Reserve bounded parent diagnostics within the same full-run output budget.
    let diagnostic_allowance = if full { 64 * 1024 } else { 0 };
    let retained_limit = log_limit - diagnostic_allowance;
    let executable = std::env::current_exe().unwrap();
    let child_entry = workload.child_entry(fixture);
    let mut command = Command::new(executable);
    command
        .args([
            child_entry,
            "--ignored",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("PE3_MODE", if full { "full" } else { "smoke" })
        // Exercise a late parent monitor with the unchanged synthetic child.
        .env(
            "PE3_FIXTURE",
            if fixture == "gap" {
                "uncooperative"
            } else {
                fixture
            },
        )
        .env("PE3_NONCE", &nonce)
        .env("PE3_SUPERVISOR_PID", std::process::id().to_string())
        .env("PE3_COOP_MS", cooperative_ms.to_string())
        .env("PE3_HARD_MS", hard_ms.to_string())
        .env("PE3_MEMORY_BYTES", memory_limit.to_string())
        .env("PE3_LOG_BYTES", log_limit.to_string())
        .env("PE3_TOOLCHAIN", "1.100.1")
        .env("PE3_SOURCE_SHA", source.unwrap_or(""))
        .env("PE3_REVIEWED_SHA", source.unwrap_or(""));
    match workload {
        Workload::Fixed { candidate, .. } => {
            command
                .env("PE3_PAIR", candidate.pair())
                .env_remove("PE3_RANGE_INPUT");
        }
        Workload::PublicRange => {
            assert!(
                full,
                "range execution requires the full supervised envelope"
            );
            command
                .env("PE3_MODE", "public-range")
                .env("PE3_RANGE_INPUT", super::PUBLIC_RANGE_INPUT)
                .env_remove("PE3_PAIR");
        }
    }
    if full {
        command.env("PE3_AUTHORIZATION", workload.authorization());
    } else {
        command.env_remove("PE3_AUTHORIZATION");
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
    let mut gap_injected = false;
    let exit;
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
        let has_ready = match ready_state(&data.stdout, pid, &nonce, child_entry, false) {
            Ok(value) => value,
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
        if monitor_late(gap) && trigger.is_empty() {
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
            pipe_closed = !send_control(&mut input, &format!("START {nonce} {remaining}"));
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
    // Recheck after joining both readers: the last bytes (including a duplicate
    // or unterminated READY) may arrive after the final process-status sample.
    let final_ready = ready_state(&data.stdout, pid, &nonce, child_entry, true);
    if (final_ready.is_err() || (ready && final_ready != Ok(true))) && trigger.is_empty() {
        trigger = "ready-protocol".into();
    }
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
        child_nonce: nonce,
        child_entry: child_entry.into(),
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

pub fn smoke() {
    super::reject_retired_execution();
    smoke_fixtures(&[
        "success",
        "cancel",
        "uncooperative",
        "memory",
        "log",
        "expired",
        "deadline",
        "guard",
        "guard-b",
        "guard-c",
    ]);
}

#[test]
#[ignore = "retired Windows harness: synthetic execution is disabled"]
fn ready_protocol_synthetic_smoke() {
    super::reject_retired_execution();
    // Historical synthetic suite retained because it shares the retired adapter.
    smoke_fixtures(&[
        "success",
        "cancel",
        "uncooperative",
        "memory",
        "log",
        "expired",
        "deadline",
        "gap",
    ]);
}

fn smoke_fixtures(fixtures: &[&str]) {
    super::reject_retired_execution();
    let _single = SingleRun::acquire();
    assert!(
        super::setting("PE3_AUTHORIZATION").is_empty(),
        "smoke must not enable full guard"
    );
    for &fixture in fixtures {
        let result = run(fixture, None);
        assert_eq!(result.fixture, fixture);
        assert_eq!(result.attempts, 1, "no automatic retry");
        assert!(result.reaped, "child must exit and be reaped");
        assert!(result.elapsed_ms < 3000, "bounded smoke runtime");
        if fixture == "gap" {
            assert!(result.max_sample_gap_ms > 250, "injected late monitor");
        } else {
            assert!(result.max_sample_gap_ms <= 250, "monitoring interval");
        }
        assert!(
            result.retained_bytes <= result.log_limit,
            "retained output cap"
        );
        assert_eq!(result.active_after_exit, 0, "no orphaned job members");
        assert!(
            result.child_pid > 0 && result.peak_working_set > 0,
            "correct process memory measurement"
        );
        if fixture == "log" {
            assert!(result.output_bytes > result.log_limit as u64);
        }
        if fixture == "memory" {
            assert!(result.peak_working_set > result.memory_limit);
        }
        if result.forced {
            assert!(
                result.termination_to_exit_ms.unwrap() < 250,
                "termination acknowledgement latency"
            );
        }
        if fixture == "cancel" {
            assert!(result.cancellation_to_exit_ms.unwrap() < 500);
        }
        match fixture {
            "success" => {
                assert_eq!(result.exit_code, Some(0));
                assert_eq!(result.outcome, "success");
                assert!(result.ready);
            }
            "guard" | "guard-b" | "guard-c" => {
                assert_ne!(result.exit_code, Some(0));
                assert!(result.output.contains("authorization required"));
                assert!(!result.ready);
            }
            "cancel" => {
                assert_eq!(result.exit_code, Some(20));
                assert!(!result.forced);
                assert!(result.output.contains("PE3_CANCELLED state=1"));
            }
            "deadline" => {
                assert_eq!(result.exit_code, Some(21));
                assert!(!result.forced);
            }
            "expired" => {
                assert_ne!(result.exit_code, Some(0));
                assert_eq!(result.trigger, "deadline");
            }
            _ => {
                assert!(result.forced);
                assert_eq!(
                    result.trigger,
                    if fixture == "uncooperative" {
                        "deadline"
                    } else if fixture == "gap" {
                        "monitor-gap"
                    } else {
                        fixture
                    }
                );
            }
        }
        println!("PE3_SMOKE {result:?}");
    }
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
        Err("full run requires reviewed clean source identity")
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

#[test]
fn synthetic_git_failure_and_truncated_output_remain_errors() {
    let failed = GitMetadataOutput {
        success: false,
        status: "exit code: 128".into(),
        stdout: Vec::new(),
        stderr: b"dubious ownership".to_vec(),
        stdout_truncated: false,
    };
    let error =
        git_metadata_result(r"C:\reviewed\repo", &["rev-parse", "HEAD"], failed).unwrap_err();
    assert!(
        error.contains("rev-parse") && error.contains("128") && error.contains("dubious ownership")
    );
    let truncated = GitMetadataOutput {
        success: true,
        status: "exit code: 0".into(),
        stdout: b"?? truncated".to_vec(),
        stderr: Vec::new(),
        stdout_truncated: true,
    };
    assert!(git_metadata_result("/repo", &["status", "--porcelain"], truncated).is_err());
}

#[test]
fn git_path_normalization_trusts_only_the_exact_repository() {
    assert_eq!(
        git_safe_directory(r"C:\work space\reviewed-repo"),
        "safe.directory=C:/work space/reviewed-repo"
    );
    assert_eq!(
        git_safe_directory("D:/reviewed/repo"),
        "safe.directory=D:/reviewed/repo"
    );
    assert_eq!(
        git_safe_directory("/reviewed/repo"),
        "safe.directory=/reviewed/repo"
    );
    assert!(!git_safe_directory(r"C:\reviewed\repo").contains('*'));
}

#[test]
fn git_failure_identifies_operation_status_cwd_and_bounded_stderr() {
    let diagnostic = git_failure(
        r"C:\reviewed\repo",
        &["status", "--porcelain"],
        "exit code: 128",
        &b"dubious ownership ".repeat(1000),
    );
    for required in [
        "status",
        "--porcelain",
        "128",
        "dubious ownership",
        "safe.directory=C:/reviewed/repo",
    ] {
        assert!(
            diagnostic.contains(required),
            "missing {required}: {diagnostic}"
        );
    }
    assert!(diagnostic.contains(r"C:\reviewed\repo") || diagnostic.contains(r"C:\\reviewed\\repo"));
    assert!(diagnostic.len() <= 4096);
    let signalled = git_failure(
        "/repo",
        &["rev-parse", "HEAD"],
        "terminated without exit code",
        b"Git stopped",
    );
    assert!(signalled.contains("terminated without exit code"));
}

#[test]
fn git_capture_drains_but_retains_only_its_fixed_byte_budget() {
    let (bytes, truncated) =
        read_git_stream(std::io::Cursor::new(vec![b'x'; 10_000]), 2048).unwrap();
    assert_eq!(bytes.len(), 2048);
    assert!(truncated);
    let (bytes, truncated) = read_git_stream(std::io::Cursor::new(b"clean"), 2048).unwrap();
    assert_eq!(bytes, b"clean");
    assert!(!truncated);
}

#[test]
#[ignore = "retired Windows harness: Git process fixture is execution-disabled"]
fn corrected_git_metadata_reads_checkout_without_claiming_it_is_clean() {
    super::reject_retired_execution();
    let repo = env!("CARGO_MANIFEST_DIR");
    let head = git_metadata(repo, &["rev-parse", "HEAD"]).unwrap();
    assert_eq!(head.trim().len(), 40);
    assert!(head.trim().bytes().all(|b| b.is_ascii_hexdigit()));
    let status = git_metadata(repo, &["status", "--porcelain"]).unwrap();
    println!(
        "PE3_GIT_METADATA cwd={repo:?} safe={:?} HEAD={head:?} status={status:?}",
        git_safe_directory(repo)
    );
    assert_eq!(
        require_clean_status(&status).is_ok(),
        status.trim().is_empty()
    );
}

#[test]
fn successful_nonempty_status_still_rejects_untracked_failure_evidence() {
    assert_eq!(require_clean_status(""), Ok(()));
    assert_eq!(
        require_clean_status("?? docs/reviews/pe3-task2c-first-full-equity.md\n"),
        Err("full run requires reviewed clean source identity")
    );
    assert!(require_clean_status(" M tests/support/pe3_supervisor.rs\n").is_err());
}

pub fn full() {
    super::reject_retired_execution();
    full_for(super::Candidate::A, true);
}

pub fn candidate_full(candidate: super::Candidate) {
    super::reject_retired_execution();
    full_for(candidate, false);
}

fn full_for(candidate: super::Candidate, legacy: bool) {
    super::reject_retired_execution();
    let _single = SingleRun::acquire();
    super::require_release();
    assert_eq!(
        super::setting("PE3_AUTHORIZATION"),
        candidate.authorization()
    );
    assert_eq!(super::setting("PE3_PAIR"), candidate.pair());
    let sha = full_source(legacy);
    // Only the explicitly authorized parent sets this identity for the child.
    // Pass it via a parameter rather than changing the process-wide environment.
    let result = run_selected("full", Some(sha.trim()), candidate, legacy);
    let verified = measurement_verification(candidate, sha.trim(), &result);
    let label = if verified.is_ok() {
        "PE3_RUN"
    } else {
        "PE3_ABORT"
    };
    let report = format!(
        "{label} source={} pair={} build=release toolchain=1.100.1 {result:?}",
        sha.trim(),
        candidate.pair()
    );
    assert!(report.len() < 60 * 1024, "bounded parent metadata budget");
    println!("{report}");
    assert_eq!(result.outcome, "success");
    assert_eq!(result.active_after_exit, 0);
    println!(
        "{}",
        verified.expect("complete candidate result, timing and applicable golden required")
    );
}

fn full_source(legacy: bool) -> String {
    super::reject_retired_execution();
    let repo = env!("CARGO_MANIFEST_DIR");
    let git = |args: &[&str]| git_metadata(repo, args).unwrap_or_else(|error| panic!("{error}"));
    let sha = git(&["rev-parse", "HEAD"]);
    require_clean_status(&git(&["status", "--porcelain"]))
        .expect("full run requires reviewed clean source identity");
    if !legacy {
        reviewed_checkout(sha.trim(), &super::setting("PE3_REVIEWED_SHA"), "")
            .expect("reviewed source SHA required");
    }
    validate_snapshot(BUILD_INPUTS, |path| {
        std::fs::read(std::path::Path::new(repo).join(path))
    })
    .expect(
        "stale executable: rebuild from the reviewed checkout before attributing its source SHA",
    );
    let compiler = Command::new("rustc").arg("-V").output().unwrap();
    assert!(
        compiler.status.success()
            && String::from_utf8_lossy(&compiler.stdout).starts_with("rustc 1.100.1 ")
    );
    sha
}

pub fn public_range_full() {
    super::reject_retired_execution();
    let _single = SingleRun::acquire();
    super::require_release();
    assert_eq!(
        super::setting("PE3_AUTHORIZATION"),
        super::PUBLIC_RANGE_AUTHORIZATION,
        "public range authorization required"
    );
    assert_eq!(
        super::setting("PE3_RANGE_INPUT"),
        super::PUBLIC_RANGE_INPUT,
        "fixed range identity required"
    );
    let sha = full_source(false);
    super::validate_public_range_guard(
        &super::setting("PE3_AUTHORIZATION"),
        &super::setting("PE3_RANGE_INPUT"),
        sha.trim(),
        &super::setting("PE3_REVIEWED_SHA"),
        true,
        cfg!(windows),
        [115000, 120000, 536870912, 1048576],
    )
    .expect("public range parent guard rejected");
    super::public_range_workload().expect("fixed range preflight failed");
    let result = run_workload("full", Some(sha.trim()), Workload::PublicRange);
    let verified = public_range_verification(sha.trim(), &result);
    let label = if verified.is_ok() {
        "PE3_RANGE_RUN"
    } else {
        "PE3_RANGE_ABORT"
    };
    let report = format!(
        "{label} source={} input={} build=release toolchain=1.100.1 {result:?}",
        sha.trim(),
        super::PUBLIC_RANGE_INPUT
    );
    assert!(report.len() < 60 * 1024, "bounded parent metadata budget");
    println!("{report}");
    println!(
        "{}",
        verified.expect("complete supervised public range result required")
    );
}

fn job_name(nonce: &str) -> Vec<u16> {
    format!("Local\\TheStudyPe3-{nonce}\0")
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

struct ValidatedResult {
    wins: u64,
    losses: u64,
    hero_equity: f64,
    villain_equity: f64,
}

fn parse_result(output: &str) -> Result<ValidatedResult, &'static str> {
    let lines: Vec<_> = output
        .lines()
        .filter(|line| line.starts_with("PE3_RESULT "))
        .collect();
    if lines.len() != 1 {
        return Err("exactly one complete result required");
    }
    let fields: Vec<_> = lines[0].split_whitespace().collect();
    if fields.len() != 9 {
        return Err("invalid result record");
    }
    let mut values = Vec::new();
    for (field, label) in fields[1..]
        .iter()
        .zip(["W=", "L=", "T=", "N=", "H2=", "V2=", "Hero=", "Villain="])
    {
        values.push(field.strip_prefix(label).ok_or("invalid result field")?);
    }
    let counts = values[..6]
        .iter()
        .map(|s| s.parse::<u64>().map_err(|_| "invalid integer"))
        .collect::<Result<Vec<_>, _>>()?;
    let [w, l, t, n, h2, v2]: [u64; 6] =
        counts.try_into().map_err(|_| "invalid counter inventory")?;
    if n != 1_712_304
        || w.checked_add(l).and_then(|s| s.checked_add(t)) != Some(n)
        || w.checked_mul(2).and_then(|s| s.checked_add(t)) != Some(h2)
        || l.checked_mul(2).and_then(|s| s.checked_add(t)) != Some(v2)
        || h2.checked_add(v2) != Some(2 * n)
    {
        return Err("invalid exact counters");
    }
    let hero = values[6].parse::<f64>().map_err(|_| "invalid equity")?;
    let villain = values[7].parse::<f64>().map_err(|_| "invalid equity")?;
    if !hero.is_finite()
        || !villain.is_finite()
        || !(0.0..=1.0).contains(&hero)
        || !(0.0..=1.0).contains(&villain)
        || hero != h2 as f64 / (2 * n) as f64
        || villain != v2 as f64 / (2 * n) as f64
        || (hero + villain - 1.0).abs() > 4.0 * f64::EPSILON
    {
        return Err("invalid equity conversion");
    }
    Ok(ValidatedResult {
        wins: w,
        losses: l,
        hero_equity: hero,
        villain_equity: villain,
    })
}

fn validate_result(output: &str) -> Result<(), &'static str> {
    parse_result(output).map(|_| ())
}

fn validate_acad_ahas(output: &str) -> Result<(), &'static str> {
    let result = parse_result(output)?;
    // Swapping c<->h and d<->s swaps the players and bijects legal boards.
    // Thus wins equal losses; this constrains no particular tie count.
    if result.wins != result.losses || result.hero_equity != 0.5 || result.villain_equity != 0.5 {
        return Err("Ac Ad / Ah As suit-symmetry golden failed");
    }
    Ok(())
}

fn verification_line(outcome: &str, active: u32, output: &str) -> Result<String, &'static str> {
    if outcome != "success" || active != 0 {
        return Err("unsuccessful process or incomplete cleanup");
    }
    validate_acad_ahas(output)?;
    Ok(format!(
        "PE3_VERIFIED {}",
        output
            .lines()
            .find(|line| line.starts_with("PE3_RESULT "))
            .unwrap()
    ))
}

fn reviewed_checkout(actual: &str, expected: &str, status: &str) -> Result<(), &'static str> {
    require_clean_status(status)?;
    if actual.len() != 40 || !actual.bytes().all(|b| b.is_ascii_hexdigit()) || actual != expected {
        return Err("reviewed source SHA required");
    }
    Ok(())
}

fn validate_complete_report(source: &str, report: &Report) -> Result<(), &'static str> {
    if report.outcome != "success"
        || report.exit_code != Some(0)
        || report.active_after_exit != 0
        || !report.reaped
        || !report.ready
        || report.forced
        || !report.trigger.is_empty()
        || report.attempts != 1
        || report.fixture != "full"
        || report.elapsed_ms > 120000
        || report.max_sample_gap_ms > 250
        || report.memory_limit != 536870912
        || report.peak_working_set > 536870912
        || report.log_limit != 1048576
        || report.output_bytes.saturating_add(64 * 1024) > 1048576
        || report.retained_bytes > 1048576 - 64 * 1024
    {
        return Err("unsuccessful process, limit violation or incomplete cleanup");
    }
    reviewed_checkout(source, source, "")?;
    if !ready_state(
        report.output.as_bytes(),
        report.child_pid,
        &report.child_nonce,
        &report.child_entry,
        true,
    )? {
        return Err("one complete exact READY record required");
    }
    Ok(())
}

fn measurement_verification(
    candidate: super::Candidate,
    source: &str,
    report: &Report,
) -> Result<String, &'static str> {
    if !matches!(
        report.child_entry.as_str(),
        "pe3_exact_acad_ahas" | "pe3_exact_candidate"
    ) {
        return Err("fixed-pair child required");
    }
    validate_complete_report(source, report)?;
    let lines: Vec<_> = report
        .output
        .lines()
        .filter(|line| line.starts_with("PE3_MEASUREMENT "))
        .collect();
    if lines.len() != 1 {
        return Err("exactly one measurement record required");
    }
    let fields: Vec<_> = lines[0].split_whitespace().collect();
    if fields.len() != 5
        || fields[1] != format!("candidate={}", candidate.id())
        || fields[2] != format!("pair={}", candidate.pair().replace(' ', "_"))
        || fields[3] != format!("source={source}")
    {
        return Err("measurement candidate, orientation or source mismatch");
    }
    let value = fields[4]
        .strip_prefix("kernel_ns=")
        .ok_or("kernel timing required")?;
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid kernel timing");
    }
    let ns = value.parse::<u128>().map_err(|_| "invalid kernel timing")?;
    if ns == 0 || ns > 120_000_000_000 || ns >= (report.elapsed_ms + 1) * 1_000_000 {
        return Err("kernel timing outside supervised window");
    }
    if candidate == super::Candidate::A {
        // Preserve the existing A-specific golden and verified-result contract.
        verification_line(&report.outcome, report.active_after_exit, &report.output)?;
    } else {
        validate_result(&report.output)?;
    }
    Ok(format!(
        "PE3_VERIFIED {} {}",
        report
            .output
            .lines()
            .find(|line| line.starts_with("PE3_RESULT "))
            .unwrap(),
        lines[0]
    ))
}

#[test]
fn reviewed_checkout_rejects_wrong_identity_and_nonempty_status() {
    let sha = "a".repeat(40);
    assert_eq!(reviewed_checkout(&sha, &sha, ""), Ok(()));
    assert!(reviewed_checkout(&sha, &"b".repeat(40), "").is_err());
    assert!(reviewed_checkout(&sha, &sha, "?? evidence.md\n").is_err());
    assert!(reviewed_checkout("bad", "bad", "").is_err());
}

fn synthetic_measurement(candidate: super::Candidate, record: &str) -> Report {
    let source = "a".repeat(40);
    Report {
        fixture: "full".into(),
        attempts: 1,
        reaped: true,
        elapsed_ms: 10,
        max_sample_gap_ms: 1,
        retained_bytes: 512,
        log_limit: 1048576,
        exit_code: Some(0),
        outcome: "success".into(),
        ready: true,
        output: format!(
            "PE3_READY=1:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n{record}\n{}\n",
            super::measurement_record(candidate, &source, 1_000_000)
        ),
        forced: false,
        trigger: String::new(),
        child_pid: 1,
        child_nonce: "a".repeat(32),
        child_entry: "pe3_exact_candidate".into(),
        peak_working_set: 1024,
        output_bytes: 512,
        cancellation_to_exit_ms: None,
        active_after_exit: 0,
        memory_limit: 536870912,
        termination_to_exit_ms: None,
    }
}

#[test]
fn candidate_measurement_applies_only_a_golden_and_preserves_generic_counts() {
    let sha = "a".repeat(40);
    let symmetric = "PE3_RESULT W=600000 L=600000 T=512304 N=1712304 H2=1712304 V2=1712304 Hero=0.5 Villain=0.5";
    let asymmetric = "PE3_RESULT W=1712304 L=0 T=0 N=1712304 H2=3424608 V2=0 Hero=1 Villain=0";
    assert!(
        measurement_verification(
            super::Candidate::A,
            &sha,
            &synthetic_measurement(super::Candidate::A, symmetric)
        )
        .unwrap()
        .starts_with("PE3_VERIFIED")
    );
    assert!(
        measurement_verification(
            super::Candidate::A,
            &sha,
            &synthetic_measurement(super::Candidate::A, asymmetric)
        )
        .is_err()
    );
    for candidate in [super::Candidate::B, super::Candidate::C] {
        assert!(
            measurement_verification(
                candidate,
                &sha,
                &synthetic_measurement(candidate, asymmetric)
            )
            .is_ok()
        );
    }
}

#[test]
fn small_nonzero_equities_roundtrip_through_the_actual_child_formatter() {
    // Independent conserved fixture: one tie, all remaining boards lost.
    // Fixed fractional precision cannot encode H2/(2*N) exactly enough.
    let hero = 1.0 / 3_424_608.0;
    let villain = 3_424_607.0 / 3_424_608.0;
    let record = format!(
        "PE3_RESULT W=0 L=1712303 T=1 N=1712304 H2=1 V2=3424607 Hero={} Villain={}",
        super::result_equity(hero),
        super::result_equity(villain)
    );
    for candidate in [super::Candidate::B, super::Candidate::C] {
        assert!(
            measurement_verification(
                candidate,
                &"a".repeat(40),
                &synthetic_measurement(candidate, &record)
            )
            .is_ok(),
            "{record}"
        );
    }
    assert_eq!(super::result_equity(hero).parse::<f64>().unwrap(), hero);
    assert_eq!(super::result_equity(0.5).parse::<f64>().unwrap(), 0.5);
}

#[test]
fn measurement_identity_timing_and_duplicate_or_corrupt_results_fail_closed() {
    let candidate = super::Candidate::B;
    let sha = "a".repeat(40);
    let record = "PE3_RESULT W=1712304 L=0 T=0 N=1712304 H2=3424608 V2=0 Hero=1 Villain=0";
    let valid = synthetic_measurement(candidate, record);
    assert!(measurement_verification(candidate, &sha, &valid).is_ok());
    let measurement = super::measurement_record(candidate, &sha, 1_000_000);
    for bad in [
        valid.output.replace(&measurement, ""),
        valid.output.replace("kernel_ns=1000000", "kernel_ns=-1"),
        valid.output.replace("kernel_ns=1000000", "kernel_ns=NaN"),
        valid.output.replace("kernel_ns=1000000", "kernel_ns=0"),
        valid
            .output
            .replace("kernel_ns=1000000", "kernel_ns=120000000001"),
        valid
            .output
            .replace("kernel_ns=1000000", "kernel_ns=11000000"),
        valid.output.replace("candidate=B", "candidate=C"),
        valid.output.replace("pair=As_Kh|Qc_Qd", "pair=Qc_Qd|As_Kh"),
        valid.output.replace(&sha, &"b".repeat(40)),
        format!("{}\n{measurement}", valid.output),
        format!("{}\n{record}", valid.output),
        valid.output.replace("N=1712304", "N=2"),
        valid.output.replace("H2=3424608", "H2=1"),
    ] {
        let mut report = synthetic_measurement(candidate, record);
        report.output = bad;
        assert!(
            measurement_verification(candidate, &sha, &report).is_err(),
            "{}",
            report.output
        );
    }
}

#[test]
fn measurement_success_requires_clean_exit_limits_and_no_retry() {
    let record = "PE3_RESULT W=1712304 L=0 T=0 N=1712304 H2=3424608 V2=0 Hero=1 Villain=0";
    let c = super::Candidate::C;
    let sha = "a".repeat(40);
    for defect in 0..12 {
        let mut r = synthetic_measurement(c, record);
        match defect {
            0 => r.exit_code = Some(101),
            1 => r.active_after_exit = 1,
            2 => r.reaped = false,
            3 => r.trigger = "memory".into(),
            4 => r.forced = true,
            5 => r.attempts = 2,
            6 => r.ready = false,
            7 => r.max_sample_gap_ms = 251,
            8 => r.peak_working_set = 536870913,
            9 => r.output_bytes = 1048577,
            10 => r.elapsed_ms = 120001,
            _ => r.outcome = "failed".into(),
        }
        assert!(measurement_verification(c, &sha, &r).is_err());
    }
}

#[test]
fn acad_ahas_golden_accepts_symmetric_synthetic_counts_with_nonzero_ties() {
    let record = "PE3_RESULT W=600000 L=600000 T=512304 N=1712304 H2=1712304 V2=1712304 Hero=0.5 Villain=0.5";
    assert_eq!(validate_result(record), Ok(()));
    assert_eq!(validate_acad_ahas(record), Ok(()));
    assert!(
        verification_line("success", 0, record)
            .unwrap()
            .starts_with("PE3_VERIFIED ")
    );
}

#[test]
fn acad_ahas_golden_rejects_asymmetry_that_general_conservation_accepts() {
    // Synthetic only: all wins, or unequal wins/losses with ties. Both have
    // complete N, correct doubled numerators and exact complementary equities.
    for record in [
        "PE3_RESULT W=1712304 L=0 T=0 N=1712304 H2=3424608 V2=0 Hero=1 Villain=0",
        "PE3_RESULT W=856152 L=0 T=856152 N=1712304 H2=2568456 V2=856152 Hero=0.75 Villain=0.25",
    ] {
        assert_eq!(validate_result(record), Ok(()));
        assert!(validate_acad_ahas(record).is_err());
    }
}

#[test]
fn rejected_golden_or_corrupt_records_cannot_receive_the_verified_label() {
    let symmetric = "PE3_RESULT W=600000 L=600000 T=512304 N=1712304 H2=1712304 V2=1712304 Hero=0.5 Villain=0.5";
    for rejected in [
        symmetric
            .replace("W=600000 L=600000 T=512304", "W=1712304 L=0 T=0")
            .replace(
                "H2=1712304 V2=1712304 Hero=0.5 Villain=0.5",
                "H2=3424608 V2=0 Hero=1 Villain=0",
            ),
        symmetric.replace("N=1712304", "N=2"),
        symmetric.replace("W=600000", "W=broken"),
        symmetric.replace("Hero=0.5 Villain=0.5", "Hero=0.75 Villain=0.25"),
        format!("{symmetric}\n{symmetric}"),
    ] {
        assert!(verification_line("success", 0, &rejected).is_err());
    }
    assert!(verification_line("failed", 0, symmetric).is_err());
    assert!(verification_line("success", 1, symmetric).is_err());
}

#[test]
#[ignore = "retired Windows harness: native Job fixture is execution-disabled"]
fn missing_job_denies_manual_execution() {
    super::reject_retired_execution();
    assert!(!verify_membership("missing-pe3-supervisor-job"));
}

#[test]
fn result_protocol_rejects_missing_partial_invalid_or_duplicate_success() {
    let valid = "PE3_RESULT W=0 L=0 T=1712304 N=1712304 H2=1712304 V2=1712304 Hero=0.5 Villain=0.5";
    assert_eq!(validate_result(valid), Ok(()));
    for bad in [
        "".into(),
        valid.replace("N=1712304", "N=2"),
        valid.replace("W=0", "W=1"),
        valid.replace("H2=1712304", "H2=1"),
        valid.replace("Hero=0.5", "Hero=NaN"),
        valid.replace("Villain=0.5", "Villain=0.6"),
        format!("{valid}\n{valid}"),
    ] {
        assert!(validate_result(&bad).is_err(), "{bad}");
    }
}
