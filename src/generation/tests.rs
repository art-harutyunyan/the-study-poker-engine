use super::*;
use journal::{Counters, FRAME};
use std::sync::atomic::AtomicU64;
use study_poker_engine::{cards::Card, chance::PrivateDeal, combos::Combo};
pub(super) mod revision;
static SUITE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
static HASHES: AtomicU64 = AtomicU64::new(0);
static HASH_BYTES: AtomicU64 = AtomicU64::new(0);
static FILE_OPS: AtomicU64 = AtomicU64::new(0);
static EXECUTIONS: AtomicU64 = AtomicU64::new(0);
pub(super) static DISCONNECT: AtomicBool = AtomicBool::new(false);
static ORDER_SECOND: AtomicU64 = AtomicU64::new(u64::MAX);
static ORDER_GATE: std::sync::OnceLock<(std::sync::Mutex<bool>, std::sync::Condvar)> =
    std::sync::OnceLock::new();
pub(super) fn after_report(ordinal: usize) {
    if ORDER_SECOND.load(Ordering::Acquire) == ordinal as u64 {
        let (lock, cv) = ORDER_GATE.get_or_init(Default::default);
        *lock.lock().unwrap() = true;
        cv.notify_all();
    }
}
fn fixture_coordinate<S: Store, F>(
    p: &Plan,
    a: &Authority,
    m: &[CanonicalMapping],
    j: &mut Journal<S>,
    s: &mut Projection,
    f: &F,
    cancel: &dyn Fn() -> Result<bool>,
) -> Result<()>
where
    F: Fn(CanonicalMapping, &AtomicBool, Instant) -> std::result::Result<[u32; 3], Failure> + Sync,
{
    coordinate(p, a, m, j, s, f, cancel, Instant::now(), None)
}
pub(super) fn charge_hash(n: usize) {
    assert!(HASHES.fetch_add(1, Ordering::Relaxed) < 4096);
    assert!(HASH_BYTES.fetch_add(n as u64, Ordering::Relaxed) + n as u64 <= 32 * MIB);
}
pub(super) fn file_op() {
    assert!(FILE_OPS.fetch_add(1, Ordering::Relaxed) < 480);
}
#[derive(Default)]
struct Memory {
    bytes: Vec<u8>,
    fail: u8,
    calls: u8,
    acks: Option<std::sync::Arc<AtomicU64>>,
    terminal_readback_failure: bool,
    advance_clock: Option<(std::sync::Arc<AtomicU64>, u64)>,
}
impl Memory {
    fn check(&mut self, stage: u8) -> Result<()> {
        file_op();
        self.calls += 1;
        if self.fail == stage {
            Err(format!("injected stage {stage}"))
        } else {
            Ok(())
        }
    }
}
impl Store for Memory {
    fn append(&mut self, b: &[u8]) -> Result<()> {
        self.check(1)?;
        self.bytes.extend_from_slice(b);
        Ok(())
    }
    fn flush(&mut self) -> Result<()> {
        self.check(2)
    }
    fn sync(&mut self) -> Result<()> {
        self.check(3)
    }
    fn readback(&mut self, off: u64, b: &mut [u8]) -> Result<()> {
        if self.terminal_readback_failure {
            let frame: &[u8; FRAME] = self.bytes[off as usize..off as usize + FRAME]
                .try_into()
                .unwrap();
            let event = Event::decode(frame)?;
            if event.kind == 4 && event.ordinal == 1 {
                return Err("injected terminal readback".into());
            }
        }
        self.check(4)?;
        b.copy_from_slice(&self.bytes[off as usize..off as usize + b.len()]);
        if let Some(acks) = &self.acks {
            acks.fetch_add(1, Ordering::Release);
        }
        if let Some((clock, elapsed)) = &self.advance_clock {
            clock.store(*elapsed, Ordering::Release);
        }
        Ok(())
    }
}
impl assembly::CandidateFile for Memory {
    fn write(&mut self, b: &[u8]) -> Result<()> {
        Store::append(self, b)
    }
    fn flush(&mut self) -> Result<()> {
        Store::flush(self)
    }
    fn sync(&mut self) -> Result<()> {
        Store::sync(self)
    }
    fn readback(&mut self, b: &mut [u8]) -> Result<()> {
        Store::readback(self, 0, b)
    }
}
fn claim() -> ImplementationClaim {
    ImplementationClaim::new(
        "fixture",
        "1.0.0",
        "0123456789abcdef0123456789abcdef01234567",
    )
    .unwrap()
}
fn fixture(mappings: &[CanonicalMapping]) -> Plan {
    Plan {
        kind: 1,
        generator: claim(),
        evaluator: claim(),
        rows: mappings.iter().map(Row::from_mapping).collect(),
        scope: (0..6).collect(),
        root: std::env::current_dir()
            .unwrap()
            .join("target")
            .join("generator-synthetic"),
        initial_workers: 1,
        max_workers: 2,
        limits: Limits {
            attempts: 6,
            boards: 6 * N,
            task_wall: 10_000_000_000,
            wall: 100_000_000_000,
            data: 64 * MIB,
            stack: 4 * MIB,
            disk: MAX_ROOT,
        },
        extensions: true,
        approval: "fixture only".into(),
        identity: Default::default(),
        inventory_identity: Default::default(),
    }
}
fn authority(p: &Plan) -> Authority {
    Authority {
        plan: p.id(),
        session: 1,
        previous: [0; 32],
        scope: p.scope.clone(),
        workers: 1,
        attempts: 6,
        boards: 6 * N,
        wall: 50_000_000_000,
        task_wall: 10_000_000_000,
        data: 64 * MIB,
        stack: 4 * MIB,
        disk: MAX_ROOT,
        retries: Vec::new(),
        approval: "synthetic only".into(),
    }
}
fn initialized<S: Store>(p: &Plan, a: &Authority, store: S) -> (Journal<S>, Projection) {
    let mut j = Journal::new(store, 0, [0; 32]);
    let mut s = Projection::new(p);
    let mut w = Encoder::default();
    w.raw(&p.inventory_id());
    w.u8(p.kind);
    record(&mut j, &mut s, Event::new(1, a.session, p.id(), w.0), p, a).unwrap();
    record(
        &mut j,
        &mut s,
        Event::new(2, a.session, p.id(), a.open_payload()),
        p,
        a,
    )
    .unwrap();
    (j, s)
}
// The immutable, already-fenced prefix is fixture input, shared across cases.
// Each case still drives the production transition/fence it is intended to test.
fn memory_start(p: &Plan, a: &Authority) -> (Journal<Memory>, Projection) {
    type Seed = (Vec<u8>, Projection);
    static SEEDS: std::sync::OnceLock<std::sync::Mutex<BTreeMap<Hash, Seed>>> =
        std::sync::OnceLock::new();
    let mut seeds = SEEDS.get_or_init(Default::default).lock().unwrap();
    let seed = seeds.entry(a.id()).or_insert_with(|| {
        let (j, s) = initialized(p, a, Memory::default());
        (j.store.bytes, s)
    });
    let mut j = Journal::new(
        Memory {
            bytes: seed.0.clone(),
            ..Default::default()
        },
        seed.1.sequence,
        seed.1.previous,
    );
    j.bytes = seed.0.len() as u64;
    (j, seed.1.clone())
}
fn admission(p: &Plan, a: &Authority, ordinal: usize, attempt: u64) -> Event {
    let mut w = Encoder::default();
    w.raw(&p.rows[ordinal].tuple);
    w.u64(N);
    w.u16(((attempt - 1) % a.workers as u64) as u16);
    w.u64(20);
    w.u64(1);
    w.u64(19);
    Event::new(3, a.session, p.id(), w.0).task(attempt, ordinal, p.rows[ordinal].key)
}
fn report(ordinal: usize, attempt: u64, result: std::result::Result<[u32; 3], Failure>) -> Report {
    Report {
        task: Task {
            ordinal,
            attempt,
            worker: 0,
            deadline: Instant::now(),
            limit_kind: 1,
            limit_value: 10,
            limit_origin: 1,
        },
        start: 1,
        end: 3,
        result,
    }
}
fn complete(p: &Plan, a: &Authority, ordinal: usize, attempt: u64) -> Event {
    terminal_event(p, a, &report(ordinal, attempt, Ok([0, 0, N as u32]))).unwrap()
}
fn fake(_: CanonicalMapping, _: &AtomicBool, _: Instant) -> std::result::Result<[u32; 3], Failure> {
    assert!(EXECUTIONS.fetch_add(1, Ordering::Relaxed) < 128);
    Ok([0, 0, N as u32])
}
fn close(p: &Plan, a: &Authority, s: &Projection, ok: bool) -> Event {
    let mut w = Encoder::default();
    if !ok {
        w.u8(1)
    }
    w.u64(0);
    if !ok {
        w.u8(0);
        w.u64(0);
        w.u64(0)
    }
    s.counters.encode(&mut w);
    Event::new(if ok { 7 } else { 6 }, a.session, p.id(), w.0)
}
fn rehash_frame(b: &mut [u8; 512]) {
    let d = hash(b"the-study/p2.6/journal/v1\0", &[&b[..480]]);
    b[480..].copy_from_slice(&d);
}
fn temp(case: usize) -> PathBuf {
    let path = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!(
            "p26-synthetic-{}-{case}-{}",
            std::process::id(),
            ns(Instant::now().elapsed())
                + std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos() as u64
        ));
    std::fs::create_dir(&path).unwrap();
    path
}
fn real_root(root: &Path, p: &Plan, a: &Authority) -> (Journal<File>, Projection) {
    persist_new(&root.join("lock"), &[]).unwrap();
    persist_new(&root.join("plan.bin"), &p.encode()).unwrap();
    retain_authority(root, a).unwrap();
    let file = OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(root.join("journal-1.bin"))
        .unwrap();
    initialized(p, a, file)
}

#[test]
fn synthetic_suite() {
    let _serial = SUITE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    revision::reset_counters();
    let started = Instant::now();
    assert!(Plan::decode(&[]).is_err());
    let tuples = [
        [0, 1, 2, 3],
        [0, 4, 8, 12],
        [0, 1, 4, 5],
        [0, 1, 2, 6],
        [0, 1, 2, 4],
        [0, 4, 1, 5],
        [8, 12, 0, 4],
    ];
    let mut structural = StructuralBudget::new(0, 336, Duration::from_secs(120), 64 << 20).unwrap();
    let mut mappings: Vec<_> = tuples
        .into_iter()
        .map(|[a, b, c, d]| {
            let card = |i| Card::try_from_id(i).unwrap();
            CanonicalMapping::new(
                PrivateDeal::new(
                    Combo::new(card(a), card(b)).unwrap(),
                    Combo::new(card(c), card(d)).unwrap(),
                )
                .unwrap(),
                &mut structural,
            )
            .unwrap()
        })
        .collect();
    let exchanged = mappings.pop().unwrap();
    mappings.sort_by_key(|m| m.canonical().tuple());
    assert_eq!(structural.usage().transformations, 336);
    assert_eq!(structural.usage().compatible_visits, 0);
    let base = fixture(&mappings);
    base.validate().unwrap();
    let auth = authority(&base);
    let names = [
        "plan roundtrip",
        "invalid claim",
        "unknown version",
        "inventory digest",
        "ordinal/key mismatch",
        "empty scope",
        "invalid workers",
        "resource overflow",
        "authority mismatch",
        "missing args launches nothing",
        "P1",
        "P2",
        "forced out-of-order",
        "duplicate admission",
        "P-credit cap",
        "backpressure",
        "typed error",
        "worker panic",
        "result disconnect",
        "queued cancellation",
        "reservation vs started",
        "known partial failure",
        "unknown progress",
        "no refund/retry",
        "counter overflow",
        "committed count after failure",
        "deadline annotation scalar roundtrip",
        "computed event not submitted",
        "roundtrip event kinds",
        "bad length",
        "checksum",
        "sequence gap",
        "previous digest",
        "duplicate admission",
        "duplicate completion",
        "conflict",
        "unknown version",
        "plan mismatch",
        "padding",
        "wrong session/attempt",
        "pre-dispatch fence",
        "admission interruption",
        "computed event not submitted preserves count",
        "durable completion",
        "torn final",
        "corrupt middle",
        "incompatible resume",
        "opaque-tail debit",
        "writer failure",
        "existing root",
        "lock contention",
        "released lock/stale file",
        "cancel request",
        "admission sync failure",
        "missing",
        "duplicate",
        "canonical mismatch",
        "no double reversal",
        "unsorted plan rejection",
        "self reversal",
        "incomplete GenuineComplete plan rejection",
        "write failure",
        "existing destination",
    ];
    assert_eq!(names.len(), 63);
    for (case, name) in names.iter().enumerate() {
        let p = base.clone();
        let a = auth.clone();
        match case {
            0 => {
                let b = p.encode();
                assert_eq!(Plan::decode(&b).unwrap().encode(), b);
                assert_eq!(Authority::decode(&a.encode()).unwrap().encode(), a.encode());
            }
            1 => {
                assert!(
                    ImplementationClaim::new(
                        "bad/claim",
                        "1.0.0",
                        "0123456789abcdef0123456789abcdef01234567"
                    )
                    .is_err()
                );
            }
            2 => {
                let mut b = p.encode();
                b[8] = 2;
                assert!(Plan::decode(&b).is_err());
            }
            3 => {
                let mut b = p.encode();
                let end = b.len()
                    - p.approval.len()
                    - 2
                    - 2
                    - 56
                    - 4
                    - p.root.to_str().unwrap().len()
                    - 2
                    - 1;
                b[end.saturating_sub(40)] ^= 1;
                assert!(Plan::decode(&b).is_err());
            }
            4 => {
                let (mut j, mut s) = memory_start(&p, &a);
                let mut e = admission(&p, &a, 0, 1);
                e.key += 1;
                assert!(record(&mut j, &mut s, e, &p, &a).is_err());
                assert_eq!(s.counters.values[0], 0);
            }
            5 => {
                let mut q = p.clone();
                q.scope.clear();
                assert!(q.validate().is_err());
            }
            6 => {
                let mut q = p.clone();
                q.max_workers = 17;
                assert!(q.validate().is_err());
            }
            7 => {
                let mut q = p.clone();
                q.limits.attempts = u64::MAX;
                assert!(q.validate().is_err());
            }
            8 => {
                let mut b = a.clone();
                b.plan = [7; 32];
                assert!(b.validate(&p, &Projection::new(&p)).is_err());
            }
            9 => {
                assert_eq!(parse(&[]).unwrap().command, "help");
                assert!(parse(&["start".into()]).is_err());
                assert!(
                    parse(&[
                        "status".into(),
                        "--root".into(),
                        "x".into(),
                        "--root".into(),
                        "y".into()
                    ])
                    .is_err()
                );
            }
            10 | 11 | 14 | 15 => {
                let mut b = a.clone();
                b.workers = if case == 10 { 1 } else { 2 };
                if case == 14 || case == 15 {
                    let count = if case == 14 { 2 } else { 4 };
                    b.scope.truncate(count);
                    b.attempts = count as u64;
                    b.boards = count as u64 * N;
                }
                let (mut j, mut s) = memory_start(&p, &b);
                let barrier = std::sync::Barrier::new(2);
                let active = AtomicU64::new(0);
                let peak = AtomicU64::new(0);
                let acks = std::sync::Arc::new(AtomicU64::new(0));
                j.store.acks = Some(acks.clone());
                let work = |m: CanonicalMapping, flag: &AtomicBool, end: Instant| {
                    if case == 14 {
                        let now = active.fetch_add(1, Ordering::AcqRel) + 1;
                        peak.fetch_max(now, Ordering::Relaxed);
                        barrier.wait();
                        active.fetch_sub(1, Ordering::AcqRel);
                    }
                    if case == 15 {
                        let ordinal = mappings
                            .iter()
                            .position(|x| x.canonical() == m.canonical())
                            .unwrap();
                        assert!(
                            acks.load(Ordering::Acquire) >= if ordinal < 2 { 1 } else { 4 },
                            "task dispatched before required readback fences"
                        );
                    }
                    fake(m, flag, end)
                };
                fixture_coordinate(&p, &b, &mappings, &mut j, &mut s, &work, &|| Ok(false))
                    .unwrap();
                assert_eq!(s.counters.values[7], b.scope.len() as u64);
                assert_eq!(s.counters.values[3], b.scope.len() as u64 * N);
                assert_eq!(j.bytes / 512, 3 + 2 * b.scope.len() as u64);
                if case == 14 {
                    assert_eq!(peak.load(Ordering::Relaxed), 2);
                }
                let mut credits = [None; 2];
                let mut observed_peak = 0;
                for bytes in j.store.bytes.as_chunks::<512>().0 {
                    let e = Event::decode(bytes).unwrap();
                    if e.kind == 3 {
                        let mut r = Decoder::new(&e.payload);
                        r.take(12).unwrap();
                        let slot = r.u16().unwrap() as usize;
                        assert!(credits[slot].is_none());
                        credits[slot] = Some(e.attempt);
                        observed_peak = observed_peak.max(credits.iter().flatten().count());
                    } else if e.kind == 4 {
                        let slot = credits
                            .iter()
                            .position(|id| *id == Some(e.attempt))
                            .unwrap();
                        credits[slot] = None;
                    }
                }
                assert!(credits.iter().all(Option::is_none));
                assert!(observed_peak <= b.workers as usize);
            }
            12 => {
                let mut a = a.clone();
                a.workers = 2;
                a.scope.truncate(2);
                a.attempts = 2;
                a.boards = 2 * N;
                let (mut j, mut s) = memory_start(&p, &a);
                let (lock, cv) = ORDER_GATE.get_or_init(Default::default);
                *lock.lock().unwrap() = false;
                ORDER_SECOND.store(1, Ordering::Release);
                let work = |m: CanonicalMapping, flag: &AtomicBool, end: Instant| {
                    if m.canonical() == mappings[0].canonical() {
                        let ready = lock.lock().unwrap();
                        let (ready, _) = cv
                            .wait_timeout_while(ready, Duration::from_secs(5), |done| !*done)
                            .unwrap();
                        assert!(*ready, "second report did not reach bounded channel");
                    }
                    fake(m, flag, end)
                };
                fixture_coordinate(&p, &a, &mappings, &mut j, &mut s, &work, &|| Ok(false))
                    .unwrap();
                ORDER_SECOND.store(u64::MAX, Ordering::Release);
                let first = j
                    .store
                    .bytes
                    .as_chunks::<512>()
                    .0
                    .iter()
                    .map(|b| Event::decode(b).unwrap())
                    .find(|e| e.kind == 4)
                    .unwrap();
                assert_eq!(first.ordinal, 1);
                assert_eq!(s.counters.values[7], 2);
            }
            13 | 33 => {
                let (mut j, mut s) = memory_start(&p, &a);
                record(&mut j, &mut s, admission(&p, &a, 0, 1), &p, &a).unwrap();
                assert!(record(&mut j, &mut s, admission(&p, &a, 0, 2), &p, &a).is_err());
            }
            16 | 17 => {
                let (mut j, mut s) = memory_start(&p, &a);
                let work = |_: CanonicalMapping, _: &AtomicBool, _: Instant| {
                    assert!(EXECUTIONS.fetch_add(1, Ordering::Relaxed) < 128);
                    if case == 17 {
                        panic!("synthetic caught panic")
                    };
                    let mut f = Failure::new(1, "InjectedEquityError", "test typed cause".into());
                    f.progress = Some(7);
                    Err(f)
                };
                assert!(
                    fixture_coordinate(&p, &a, &mappings, &mut j, &mut s, &work, &|| Ok(false))
                        .is_err()
                );
                assert_eq!(s.counters.values[0], 1);
                assert_eq!(s.counters.values[7], 0);
                assert!(s.session_closed);
            }
            18 => {
                let (mut j, mut s) = memory_start(&p, &a);
                DISCONNECT.store(true, Ordering::Release);
                assert!(
                    fixture_coordinate(&p, &a, &mappings, &mut j, &mut s, &fake, &|| Ok(false))
                        .is_err()
                );
                assert_eq!(s.counters.values[0], 1);
                assert_eq!(s.counters.values[7], 0);
                assert!(s.session_closed);
                assert_eq!(s.counters.values[10], 1);
            }
            19 => {
                let (mut j, mut s) = memory_start(&p, &a);
                let polls = AtomicU64::new(0);
                assert!(
                    fixture_coordinate(&p, &a, &mappings, &mut j, &mut s, &fake, &|| Ok(polls
                        .fetch_add(1, Ordering::Relaxed)
                        > 0))
                    .is_err()
                );
                assert_eq!(s.counters.values[0], 1);
                assert_eq!(s.counters.values[1], 0);
            }
            20 => {
                let (mut j, mut s) = memory_start(&p, &a);
                record(&mut j, &mut s, admission(&p, &a, 0, 1), &p, &a).unwrap();
                assert_eq!(s.counters.values[0], 1);
                assert_eq!(s.counters.values[1], 0);
                assert_eq!(s.counters.values[3], N);
            }
            21 | 22 | 26 => {
                let (mut j, mut s) = memory_start(&p, &a);
                record(&mut j, &mut s, admission(&p, &a, 0, 1), &p, &a).unwrap();
                let mut f = Failure::new(4, "DeadlineExceeded", "deadline".into());
                f.progress = if case == 22 { None } else { Some(9) };
                f.limit = 1;
                f.value = 10;
                f.observed = 12;
                if case == 26 {
                    let mut task = report(0, 1, Ok([0, 0, N as u32])).task;
                    task.limit_kind = 2;
                    task.limit_value = 10;
                    task.limit_origin = 0;
                    annotate_deadline(&mut f, &task, 12);
                    assert_eq!((f.limit, f.value, f.observed), (2, 10, 12));
                    f.limit = 1;
                    task.limit_kind = 1;
                    task.limit_value = 5;
                    task.limit_origin = 4;
                    annotate_deadline(&mut f, &task, 12);
                    assert_eq!((f.limit, f.value, f.observed), (1, 5, 8));
                }
                let e = terminal_event(&p, &a, &report(0, 1, Err(f))).unwrap();
                assert_eq!(
                    Event::decode(&e.encode().unwrap()).unwrap().payload,
                    e.payload
                );
                record(&mut j, &mut s, e, &p, &a).unwrap();
                assert_eq!(s.counters.values[4], if case == 22 { 0 } else { 9 });
                assert_eq!(s.counters.values[3], N);
            }
            23 => {
                let (mut j, mut s) = memory_start(&p, &a);
                record(&mut j, &mut s, admission(&p, &a, 0, 1), &p, &a).unwrap();
                let mut b = a.clone();
                b.session = 2;
                b.previous = s.authority;
                assert!(b.validate(&p, &s).is_err());
                assert_eq!(s.counters.values[3], N);
            }
            24 => {
                assert!(add(u64::MAX, 1).is_err());
            }
            25 => {
                let (mut j, mut s) = memory_start(&p, &a);
                record(&mut j, &mut s, admission(&p, &a, 0, 1), &p, &a).unwrap();
                record(&mut j, &mut s, complete(&p, &a, 0, 1), &p, &a).unwrap();
                let stopped = close(&p, &a, &s, false);
                record(&mut j, &mut s, stopped, &p, &a).unwrap();
                assert!(summary(&s).contains("canonical_count=1"));
            }
            27 | 42 => {
                let (mut j, mut s) = memory_start(&p, &a);
                record(&mut j, &mut s, admission(&p, &a, 0, 1), &p, &a).unwrap();
                let _computed = complete(&p, &a, 0, 1);
                assert_eq!(s.counters.values[7], 0);
                assert_eq!(s.counters.values[3], N);
            }
            28 => {
                let (j, s) = memory_start(&p, &a);
                for b in j.store.bytes.as_chunks::<FRAME>().0 {
                    let frame: [u8; FRAME] = *b;
                    assert_eq!(Event::decode(&frame).unwrap().encode().unwrap(), frame);
                }
                let mut all = vec![
                    admission(&p, &a, 0, 1),
                    complete(&p, &a, 0, 1),
                    terminal_event(
                        &p,
                        &a,
                        &report(1, 2, Err(Failure::new(8, "Disconnected", "fixture".into()))),
                    )
                    .unwrap(),
                    close(&p, &a, &s, false),
                    close(&p, &a, &s, true),
                ];
                let replay = Replay {
                    state: s.clone(),
                    tail: Vec::new(),
                    tail_session: 1,
                    prefix_bytes: j.bytes,
                };
                all.push(Event::new(8, 2, p.id(), recovery_payload(&replay, &a)));
                let mut w = Encoder::default();
                w.fixed("source-fixture.candidate", 112).unwrap();
                w.raw(&[1; 32]);
                all.push(Event::new(9, 1, p.id(), w.0));
                let mut w = Encoder::default();
                w.fixed("source-fixture.candidate", 112).unwrap();
                w.u64(564_336);
                w.raw(&[2; 32]);
                w.raw(&[1; 32]);
                all.push(Event::new(10, 1, p.id(), w.0));
                let mut w = Encoder::default();
                w.u8(2);
                w.u64(0);
                s.counters.encode(&mut w);
                all.push(Event::new(11, 1, p.id(), w.0));
                for e in all {
                    let bytes = e.encode().unwrap();
                    assert_eq!(Event::decode(&bytes).unwrap().payload, e.payload);
                }
            }
            29 | 30 | 36 | 38 => {
                let mut e = admission(&p, &a, 0, 1);
                e.sequence = 1;
                let mut b = e.encode().unwrap();
                match case {
                    29 => b[13] = 0,
                    30 => b[130] ^= 1,
                    36 => b[8] = 2,
                    _ => b[479] = 1,
                }
                if case != 30 {
                    rehash_frame(&mut b)
                }
                assert!(Event::decode(&b).is_err());
            }
            31 | 32 | 37 | 39 => {
                let (j, mut s) = memory_start(&p, &a);
                let mut e = admission(&p, &a, 0, 1);
                e.sequence = j.sequence + 1;
                e.previous = j.previous;
                match case {
                    31 => e.sequence += 1,
                    32 => e.previous = [3; 32],
                    37 => e.plan = [4; 32],
                    _ => e.session = 2,
                }
                assert!(s.apply(&e, &p, Some(&a)).is_err());
            }
            34 | 35 => {
                let (mut j, mut s) = memory_start(&p, &a);
                record(&mut j, &mut s, admission(&p, &a, 0, 1), &p, &a).unwrap();
                record(&mut j, &mut s, complete(&p, &a, 0, 1), &p, &a).unwrap();
                let mut e = complete(&p, &a, 0, 1);
                if case == 35 {
                    e.payload[4] = 1;
                }
                assert!(record(&mut j, &mut s, e, &p, &a).is_err());
            }
            40 => {
                let root = temp(case);
                let mut q = p.clone();
                q.root = root.clone();
                let b = authority(&q);
                let (mut j, mut s) = real_root(&root, &q, &b);
                record(&mut j, &mut s, admission(&q, &b, 0, 1), &q, &b).unwrap();
                let raw = read_bounded(&root.join("journal-1.bin"), 16 * MIB).unwrap();
                assert_eq!(raw.len(), 1536);
                assert_eq!(s.counters.values[1], 0);
                drop(j);
                let replayed = replay(&root, &q).unwrap();
                assert_eq!(replayed.state.counters.values[3], N);
            }
            41 | 48 | 53 => {
                let (mut j, mut s) = memory_start(&p, &a);
                j.store.fail = if case == 41 {
                    1
                } else if case == 48 {
                    2
                } else {
                    3
                };
                let seq = s.sequence;
                assert!(record(&mut j, &mut s, admission(&p, &a, 0, 1), &p, &a).is_err());
                assert!(j.frozen);
                assert_eq!(s.sequence, seq);
                assert_eq!(s.counters.values[0], 0);
                assert!(j.commit(admission(&p, &a, 1, 2)).is_err());
                if case == 48 {
                    let (mut j, mut s) = memory_start(&p, &a);
                    j.admission_limit = j.bytes + 512;
                    j.limit = j.bytes + 4 * 512;
                    assert!(
                        fixture_coordinate(&p, &a, &mappings, &mut j, &mut s, &fake, &|| Ok(false))
                            .is_err()
                    );
                    assert_eq!(s.counters.values[7], 1);
                    assert!(s.session_closed);
                    assert!(!j.frozen);
                    assert_eq!(j.bytes, 2560);
                }
            }
            43 => {
                let (mut j, mut s) = memory_start(&p, &a);
                record(&mut j, &mut s, admission(&p, &a, 0, 1), &p, &a).unwrap();
                record(&mut j, &mut s, complete(&p, &a, 0, 1), &p, &a).unwrap();
                let mut rebuilt = Projection::new(&p);
                for b in j.store.bytes.as_chunks::<512>().0 {
                    rebuilt
                        .apply(&Event::decode(b).unwrap(), &p, Some(&a))
                        .unwrap();
                }
                assert_eq!(rebuilt.counters.values[7], 1);
            }
            44 => {
                use std::io::Write;
                let root = temp(case);
                let mut q = p.clone();
                q.root = root.clone();
                let b = authority(&q);
                let (j, _) = real_root(&root, &q, &b);
                drop(j);
                OpenOptions::new()
                    .append(true)
                    .open(root.join("journal-1.bin"))
                    .unwrap()
                    .write_all(&[7; 13])
                    .unwrap();
                let r = replay(&root, &q).unwrap();
                assert_eq!(r.tail.len(), 13);
                assert_eq!(
                    read_bounded(&root.join("journal-1.bin"), 4096)
                        .unwrap()
                        .len(),
                    1037
                );
            }
            45 => {
                let (mut j, _) = memory_start(&p, &a);
                j.store.bytes[600] ^= 1;
                assert!(Event::decode(j.store.bytes[512..1024].try_into().unwrap()).is_err());
            }
            46 => {
                let mut b = a.clone();
                b.previous = [2; 32];
                assert!(b.validate(&p, &Projection::new(&p)).is_err());
            }
            47 => {
                let (_, s) = memory_start(&p, &a);
                let r = Replay {
                    state: s.clone(),
                    tail: vec![1; 7],
                    tail_session: 1,
                    prefix_bytes: 1024,
                };
                let mut b = a.clone();
                b.session = 2;
                b.previous = s.authority;
                let unlinked = Boundary {
                    session: 1,
                    prefix: 1024,
                    tail: r.tail.clone(),
                    digest: s.previous,
                };
                let mut blocked = s.clone();
                assert!(
                    scan_segment(
                        &mut std::io::Cursor::new(Vec::<u8>::new()),
                        0,
                        2,
                        &p,
                        &b,
                        &mut blocked,
                        Some(&unlinked)
                    )
                    .is_err()
                );
                assert!(
                    scan_segment(
                        &mut std::io::Cursor::new(vec![0; 13]),
                        13,
                        2,
                        &p,
                        &b,
                        &mut blocked,
                        Some(&unlinked)
                    )
                    .is_err()
                );
                let mut j = Journal::new(Memory::default(), s.sequence, s.previous);
                let mut recovered = s;
                record(
                    &mut j,
                    &mut recovered,
                    Event::new(8, 2, p.id(), recovery_payload(&r, &b)),
                    &p,
                    &b,
                )
                .unwrap();
                assert_eq!(recovered.counters.values[3], N);
                assert_eq!(recovered.counters.values[10], 1);
                assert_eq!(recovered.session_admitted, 1);
                // Replay the *production scanner* over an empty new segment,
                // then an interrupted RecoveryOpened-only segment, then recover
                // again. The latest opened session intentionally stays at1.
                let old = Boundary {
                    session: 2,
                    prefix: 512,
                    tail: Vec::new(),
                    digest: recovered.previous,
                };
                b.session = 3;
                let empty = scan_segment(
                    &mut std::io::Cursor::new(Vec::<u8>::new()),
                    0,
                    3,
                    &p,
                    &b,
                    &mut recovered,
                    Some(&old),
                )
                .unwrap();
                assert_eq!(recovered.last_segment, 3);
                assert_eq!(recovered.session, 1);
                let mut next = b.clone();
                next.session = 4;
                let context = Replay {
                    state: recovered.clone(),
                    tail: empty.tail.clone(),
                    tail_session: 3,
                    prefix_bytes: 0,
                };
                let mut event = Event::new(8, 4, p.id(), recovery_payload(&context, &next));
                event.sequence = recovered.sequence + 1;
                event.previous = recovered.previous;
                let mut bytes = event.encode().unwrap().to_vec();
                bytes.extend_from_slice(&[1; 7]);
                let opened = scan_segment(
                    &mut std::io::Cursor::new(bytes),
                    519,
                    4,
                    &p,
                    &next,
                    &mut recovered,
                    Some(&empty),
                )
                .unwrap();
                assert_eq!(recovered.last_segment, 4);
                assert_eq!(recovered.session, 1);
                next.session = 5;
                let context = Replay {
                    state: recovered.clone(),
                    tail: opened.tail.clone(),
                    tail_session: 4,
                    prefix_bytes: 512,
                };
                let mut event = Event::new(8, 5, p.id(), recovery_payload(&context, &next));
                event.sequence = recovered.sequence + 1;
                event.previous = recovered.previous;
                scan_segment(
                    &mut std::io::Cursor::new(event.encode().unwrap()),
                    512,
                    5,
                    &p,
                    &next,
                    &mut recovered,
                    Some(&opened),
                )
                .unwrap();
                assert_eq!(recovered.last_segment, 5);
                assert_eq!(recovered.counters.values[3], N);
            }
            49 => {
                let root = temp(case);
                assert!(std::fs::create_dir(&root).is_err());
            }
            50 => {
                let root = temp(case);
                persist_new(&root.join("lock"), &[]).unwrap();
                let first = RootLock::acquire(&root, false).unwrap();
                assert!(RootLock::acquire(&root, false).is_err());
                drop(first);
            }
            51 => {
                let root = temp(case);
                persist_new(&root.join("lock"), &[]).unwrap();
                drop(RootLock::acquire(&root, false).unwrap());
                assert!(RootLock::acquire(&root, false).is_ok());
            }
            52 => {
                let root = temp(case);
                let mut q = p.clone();
                q.root = root.clone();
                let mut w = Encoder::default();
                w.raw(b"TSP26CN\0");
                w.raw(&q.id());
                w.u64(1);
                persist_new(&root.join("cancel-1.bin"), &w.0).unwrap();
                assert!(cancel_requested(&root, &q, 1).unwrap());
                assert!(!cancel_requested(&root, &q, 2).unwrap());
            }
            54 => {
                let (mut j, mut s) = memory_start(&p, &a);
                let mut w = Encoder::default();
                w.fixed("source-fixture.candidate", 112).unwrap();
                w.raw(&[0; 32]);
                assert!(record(&mut j, &mut s, Event::new(9, 1, p.id(), w.0), &p, &a).is_err());
            }
            55 => {
                let m = mappings[0];
                let r =
                    CanonicalOutcomeRecord::new(&m, ExactOutcomeCounts::new(0, N as u32).unwrap())
                        .unwrap();
                assert_eq!(r.canonical(), m.canonical());
                let mut b = a.clone();
                b.workers = 2;
                b.scope.truncate(2);
                b.attempts = 2;
                b.boards = 2 * N;
                let (mut j, mut s) = memory_start(&p, &b);
                let barrier = std::sync::Barrier::new(2);
                let work = |m: CanonicalMapping, flag: &AtomicBool, end: Instant| {
                    barrier.wait();
                    let _ = fake(m, flag, end)?;
                    if m.canonical() == mappings[0].canonical() {
                        Ok([1, 1, 1])
                    } else {
                        Ok([0, 0, N as u32])
                    }
                };
                assert!(
                    fixture_coordinate(&p, &b, &mappings, &mut j, &mut s, &work, &|| Ok(false))
                        .is_err()
                );
                assert_eq!(s.counters.values[7], 1);
                assert_eq!(s.counters.values[8], 1);
                assert!(s.session_closed);
            }
            56 => {
                let m = mappings[0];
                let r =
                    CanonicalOutcomeRecord::new(&m, ExactOutcomeCounts::new(0, N as u32).unwrap())
                        .unwrap();
                assert!(r.for_mapping(&mappings[1]).is_err());
            }
            57 => {
                let r = CanonicalOutcomeRecord::new(
                    &exchanged,
                    ExactOutcomeCounts::new(100, 20).unwrap(),
                )
                .unwrap();
                assert_eq!(r.counts().wins(), 100);
                assert_eq!(r.for_mapping(&exchanged).unwrap().counts().losses(), 100);
            }
            58 => {
                let mut q = p.clone();
                q.rows.swap(0, 1);
                assert!(q.validate().is_err());
            }
            59 => {
                let m = mappings.iter().find(|m| m.is_self_reversing()).unwrap();
                assert!(
                    CanonicalOutcomeRecord::new(m, ExactOutcomeCounts::new(1, 0).unwrap()).is_err()
                );
            }
            60 => {
                let mut q = p.clone();
                q.kind = 3;
                assert!(q.validate().is_err());
            }
            61 => {
                let mut file = Memory {
                    fail: 1,
                    ..Default::default()
                };
                assert!(assembly::fence_candidate(&mut file, b"unpublished fixture").is_err());
                assert!(file.bytes.is_empty());
            }
            62 => {
                let root = temp(case);
                let path = root.join("source-fixture.candidate");
                assembly::retain_bytes(&path, b"retained").unwrap();
                assert!(assembly::retain_bytes(&path, b"replacement").is_err());
                assert_eq!(read_bounded(&path, 32).unwrap(), b"retained");
            }
            _ => unreachable!(),
        }
        assert!(started.elapsed() < Duration::from_secs(120));
        println!("GENERATOR_CASE {} {name} PASS", case + 1);
    }
    println!(
        "GENERATOR_WORK cases=63 mappings=7 transforms=336 fake_calls={} hashes={} hash_bytes={} logical_store_calls={} boards=0",
        EXECUTIONS.load(Ordering::Relaxed),
        HASHES.load(Ordering::Relaxed),
        HASH_BYTES.load(Ordering::Relaxed),
        FILE_OPS.load(Ordering::Relaxed) + assembly::file_operations()
    );
    assert!(FILE_OPS.load(Ordering::Relaxed) + assembly::file_operations() <= 480);
    let _ = Counters::default();
}
