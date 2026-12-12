use super::*;
use std::sync::{Condvar, Mutex};

// Scheduling only: reports, credits and fences use the real coordinator.
#[derive(Default)]
pub(in crate::generation) struct Probe {
    gate: (Mutex<(bool, bool)>, Condvar),
    forced: AtomicBool,
    pub cancelled: AtomicBool,
    pub overrun: bool,
    fallback: bool,
    identity: u8,
}
fn wait_until(mut ready: impl FnMut() -> bool) {
    let start = Instant::now();
    while !ready() {
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "synthetic synchronization timeout"
        );
        std::thread::yield_now();
    }
}
impl Probe {
    pub fn mutate_report(&self, mut r: Report) -> Report {
        if r.task.ordinal == 1 {
            if self.identity == 1 {
                r.task.worker = usize::MAX;
            }
            if self.identity == 2 {
                r.task.attempt = 1;
            }
        }
        r
    }
    pub fn before_task(&self, t: &Task) -> bool {
        self.fallback && t.worker == 0 && t.ordinal == 2
    }
    pub fn force_timeout(
        &self,
        finished: impl Fn() -> bool,
        busy: &[bool],
        s: &Projection,
    ) -> bool {
        if self.fallback
            && busy.iter().all(|b| *b)
            && s.counters.values[7] == 1
            && !self.forced.swap(true, Ordering::AcqRel)
        {
            wait_until(finished);
            return true;
        }
        false
    }
    pub fn before_fallback(&self) {
        if self.forced.load(Ordering::Acquire) {
            let mut gate = self.gate.0.lock().unwrap();
            gate.0 = true;
            self.gate.1.notify_all();
            let (gate, _) = self
                .gate
                .1
                .wait_timeout_while(gate, Duration::from_secs(5), |g| !g.1)
                .unwrap();
            assert!(gate.1, "report not queued before fallback");
        }
    }
    fn wait_for_fallback(&self) {
        let gate = self.gate.0.lock().unwrap();
        let (gate, _) = self
            .gate
            .1
            .wait_timeout_while(gate, Duration::from_secs(5), |g| !g.0)
            .unwrap();
        assert!(gate.0, "fallback did not release worker");
    }
    pub fn after_report(&self, ordinal: usize, flag: &AtomicBool) {
        if self.fallback && ordinal == 1 {
            self.gate.0.lock().unwrap().1 = true;
            self.gate.1.notify_all();
            wait_until(|| flag.load(Ordering::Acquire));
            self.cancelled.store(true, Ordering::Release);
        }
    }
    pub fn closure_elapsed(&self, actual: u64, wall: u64) -> u64 {
        if self.overrun { wall + 1 } else { actual }
    }
}
pub(super) fn reset_counters() {
    for c in [&HASHES, &HASH_BYTES, &FILE_OPS, &EXECUTIONS] {
        c.store(0, Ordering::Relaxed);
    }
}
fn mappings() -> Vec<CanonicalMapping> {
    let mut budget = StructuralBudget::new(0, 288, Duration::from_secs(5), 64 << 20).unwrap();
    let mut rows: Vec<_> = [
        [0, 1, 2, 3],
        [0, 4, 8, 12],
        [0, 1, 4, 5],
        [0, 1, 2, 6],
        [0, 1, 2, 4],
        [0, 4, 1, 5],
    ]
    .into_iter()
    .map(|[a, b, c, d]| {
        let card = |id| Card::try_from_id(id).unwrap();
        CanonicalMapping::new(
            PrivateDeal::new(
                Combo::new(card(a), card(b)).unwrap(),
                Combo::new(card(c), card(d)).unwrap(),
            )
            .unwrap(),
            &mut budget,
        )
        .unwrap()
    })
    .collect();
    rows.sort_by_key(|m| m.canonical().tuple());
    rows
}
#[test]
fn fallback_validation_stops_admission_and_cancels_active_work() {
    fallback_failure(false);
}
#[test]
fn fallback_terminal_readback_keeps_live_report_and_reservations() {
    fallback_failure(true);
}
fn fallback_failure(readback: bool) {
    let _serial = SUITE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    reset_counters();
    let rows = mappings();
    let p = fixture(&rows);
    let mut a = authority(&p);
    a.workers = 2;
    let (mut j, mut s) = memory_start(&p, &a);
    j.store.terminal_readback_failure = readback;
    let probe = Probe {
        fallback: true,
        ..Default::default()
    };
    let work = |m: CanonicalMapping, _: &AtomicBool, _: Instant| {
        if m.canonical() == rows[1].canonical() {
            probe.wait_for_fallback();
            Ok(if readback {
                [0, 0, N as u32]
            } else {
                [1, 0, 0]
            })
        } else {
            Ok([0, 0, N as u32])
        }
    };
    let error = coordinate(
        &p,
        &a,
        &rows,
        &mut j,
        &mut s,
        &work,
        &|| Ok(false),
        Instant::now(),
        Some(&probe),
    )
    .unwrap_err();
    assert!(probe.forced.load(Ordering::Acquire));
    assert!(probe.cancelled.load(Ordering::Acquire));
    assert_eq!(s.counters.values[0], 3, "admission after observed failure");
    assert_eq!(
        s.counters.values[3],
        3 * N,
        "reservations must remain consumed"
    );
    assert_eq!(s.counters.values[7], 1, "earlier valid commitment lost");
    assert_eq!(s.committed[0], Some([0, 0, N as u32]));
    if readback {
        assert!(j.frozen);
        assert!(
            error.contains("ordinal: 1"),
            "consumed uncommitted report missing: {error}"
        );
        assert_eq!(
            s.active[1],
            Some(2),
            "failed fence must not release durable credit"
        );
        // Full frame reached the store but the original writer did not acknowledge
        // it. Recovery scans actual bytes, retains valid counts, and classifies
        // the other admission as unknown without dispatch or a refund.
        let bytes = j.store.bytes.clone();
        let mut recovered = Projection::new(&p);
        let boundary = scan_segment(
            &mut std::io::Cursor::new(&bytes),
            bytes.len() as u64,
            1,
            &p,
            &a,
            &mut recovered,
            None,
        )
        .unwrap();
        assert_eq!(recovered.counters.committed(), 2);
        assert_eq!(recovered.counters.reserved_boards(), 3 * N);
        let prior = Replay {
            state: recovered.clone(),
            tail: boundary.tail,
            tail_session: 1,
            prefix_bytes: boundary.prefix,
        };
        let mut next = a.clone();
        next.session = 2;
        next.previous = recovered.authority;
        next.scope = vec![2];
        next.attempts = 1;
        next.boards = N;
        assert!(
            next.validate(&p, &recovered).is_err(),
            "implicit retry accepted"
        );
        next.retries = vec![2];
        next.validate(&p, &recovered).unwrap();
        let mut next_journal =
            Journal::new(Memory::default(), recovered.sequence, recovered.previous);
        record(
            &mut next_journal,
            &mut recovered,
            Event::new(8, 2, p.id(), recovery_payload(&prior, &next)),
            &p,
            &next,
        )
        .unwrap();
        assert_eq!(recovered.counters.unknown(), 1);
        assert_eq!(recovered.counters.admitted(), 3);
        assert_eq!(recovered.counters.reserved_boards(), 3 * N);
        assert_eq!(recovered.counters.committed(), 2);
        assert_eq!(recovered.outstanding_attempts(), 0);
        assert!(recovered.active.iter().all(Option::is_none));
        assert_eq!(EXECUTIONS.load(Ordering::Relaxed), 0);
    } else {
        assert_eq!(s.counters.values[8], 1);
        assert_eq!(s.counters.values[10], 1);
        assert!(s.active.iter().all(Option::is_none));
    }
    println!(
        "R1_FALLBACK readback={readback} admitted=3 reserved={} committed=1 error={error}",
        3 * N
    );
}

#[test]
fn joined_scope_overrun_is_operational_failure_not_lost_math() {
    let _serial = SUITE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    reset_counters();
    let rows = mappings();
    let p = fixture(&rows);
    let mut a = authority(&p);
    a.scope.truncate(1);
    a.attempts = 1;
    a.boards = N;
    let (mut j, mut s) = memory_start(&p, &a);
    let probe = Probe {
        overrun: true,
        ..Default::default()
    };
    let result = coordinate(
        &p,
        &a,
        &rows,
        &mut j,
        &mut s,
        &fake,
        &|| Ok(false),
        Instant::now(),
        Some(&probe),
    );
    assert!(
        result.is_err(),
        "observed post-join wall overrun reported success"
    );
    assert_eq!(s.counters.values[7], 1);
    assert!(s.session_closed);
    assert!(s.published.is_none());
    let last = Event::decode(j.store.bytes.last_chunk::<512>().unwrap()).unwrap();
    assert_eq!(last.kind, 6);
    assert_eq!(last.payload[9], 2);
}

#[test]
fn summary_and_terminal_fence_overruns_fail_without_rewriting_prior_records() {
    let _serial = SUITE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    reset_counters();
    for crossing in 0..3 {
        let rows = mappings();
        let p = fixture(&rows);
        let a = authority(&p);
        let (mut j, mut s) = memory_start(&p, &a);
        let clock = std::sync::Arc::new(AtomicU64::new(if crossing == 0 { a.wall + 1 } else { 1 }));
        let mut saved = Vec::new();
        if crossing == 2 {
            j.store.advance_clock = Some((clock.clone(), a.wall + 1));
        }
        let result = finish_observed(
            &p,
            &a,
            &mut j,
            &mut s,
            &|| clock.load(Ordering::Acquire),
            &mut |b| {
                saved.extend_from_slice(b);
                if crossing == 1 {
                    clock.store(a.wall + 1, Ordering::Release);
                }
                Ok(())
            },
            3,
        );
        assert!(
            result.is_err(),
            "overrun at fence {crossing} reported success"
        );
        let terminal = Event::decode(j.store.bytes.last_chunk::<512>().unwrap()).unwrap();
        assert_eq!(terminal.kind, 11);
        assert_eq!(terminal.payload[0], if crossing == 2 { 3 } else { 2 });
        assert_eq!(s.counters.values[7], 0);
        assert!(s.published.is_none());
        assert!(result.unwrap_err().contains("overrun"));
    }
}

#[test]
fn interrupted_status_reports_unknown_progress_without_mutation_or_dispatch() {
    let _serial = SUITE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    reset_counters();
    let rows = mappings();
    let mut p = fixture(&rows);
    p.root = temp(104);
    let a = authority(&p);
    let (mut j, mut s) = real_root(&p.root, &p, &a);
    record(&mut j, &mut s, admission(&p, &a, 0, 1), &p, &a).unwrap();
    drop(j);
    let path = p.root.join("journal-1.bin");
    let before = std::fs::read(&path).unwrap();
    let status = run(vec![
        "status".into(),
        "--root".into(),
        p.root.to_str().unwrap().into(),
    ])
    .unwrap();
    assert!(status.contains("outstanding_attempts=1"), "{status}");
    assert!(
        status.contains("execution_progress_unavailable=true"),
        "{status}"
    );
    assert!(
        status.contains("session_state=open_or_interrupted"),
        "{status}"
    );
    assert!(status.contains("unknown=0"));
    assert!(status.contains("reserved_boards=1712304"));
    assert_eq!(before, std::fs::read(path).unwrap());
    assert_eq!(EXECUTIONS.load(Ordering::Relaxed), 0);
}

#[test]
fn distinct_outcomes_survive_reverse_completion_and_replay() {
    let _serial = SUITE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    reset_counters();
    let rows = mappings();
    let p = fixture(&rows);
    let mut a = authority(&p);
    a.scope = rows
        .iter()
        .enumerate()
        .filter(|(_, m)| !m.is_self_reversing())
        .map(|(i, _)| i)
        .take(2)
        .collect();
    assert_eq!(a.scope.len(), 2);
    a.workers = 2;
    a.attempts = 2;
    a.boards = 2 * N;
    let first = a.scope[0];
    let second = a.scope[1];
    let (mut j, mut s) = memory_start(&p, &a);
    let (lock, cv) = ORDER_GATE.get_or_init(Default::default);
    *lock.lock().unwrap() = false;
    ORDER_SECOND.store(second as u64, Ordering::Release);
    let work = |m: CanonicalMapping, _: &AtomicBool, _: Instant| {
        if m.canonical() == rows[first].canonical() {
            let ready = lock.lock().unwrap();
            let (ready, _) = cv
                .wait_timeout_while(ready, Duration::from_secs(5), |b| !*b)
                .unwrap();
            assert!(*ready);
            Ok([100, N as u32 - 120, 20])
        } else {
            Ok([200, N as u32 - 230, 30])
        }
    };
    fixture_coordinate(&p, &a, &rows, &mut j, &mut s, &work, &|| Ok(false)).unwrap();
    ORDER_SECOND.store(u64::MAX, Ordering::Release);
    let events: Vec<_> = j
        .store
        .bytes
        .as_chunks::<512>()
        .0
        .iter()
        .map(|b| Event::decode(b).unwrap())
        .collect();
    assert_eq!(
        events.iter().find(|e| e.kind == 4).unwrap().ordinal,
        second as u32
    );
    let mut rebuilt = Projection::new(&p);
    for e in &events {
        rebuilt.apply(e, &p, Some(&a)).unwrap();
    }
    assert_eq!(rebuilt.committed[first], Some([100, N as u32 - 120, 20]));
    assert_eq!(rebuilt.committed[second], Some([200, N as u32 - 230, 30]));
    assert_eq!(rebuilt.committed, s.committed);
    // Canonical payload is not reversed on storage. Reverse only on request.
    let tuple = rows[first].canonical().tuple();
    let card = |i| Card::try_from_id(i).unwrap();
    let swapped = PrivateDeal::new(
        Combo::new(card(tuple[2]), card(tuple[3])).unwrap(),
        Combo::new(card(tuple[0]), card(tuple[1])).unwrap(),
    )
    .unwrap();
    let mut b = StructuralBudget::new(0, 48, Duration::from_secs(5), 64 << 20).unwrap();
    let reversed = CanonicalMapping::new(swapped, &mut b).unwrap();
    let [wins, _, ties] = rebuilt.committed[first].unwrap();
    let record =
        CanonicalOutcomeRecord::new(&reversed, ExactOutcomeCounts::new(wins, ties).unwrap())
            .unwrap();
    assert_eq!(
        record.for_mapping(&reversed).unwrap().counts().wins(),
        N as u32 - 120
    );
    assert_eq!(
        record.for_mapping(&reversed).unwrap().counts().losses(),
        100
    );
    // Fill complete small synthetic scopes in both completion orders, then use
    // the actual production assembly handoff and encoder, with one fixed manifest.
    let mut selected = vec![None; 2];
    selected[1] = rebuilt.committed[second];
    selected[0] = rebuilt.committed[first];
    let chosen = [rows[first], rows[second]];
    let assembled = assembly::ordered_records(&selected, &chosen).unwrap();
    // A separate single-worker synthetic execution necessarily commits in the
    // opposite order, using the same plan/manifest/outcomes and no real equity.
    let mut serial_authority = a.clone();
    serial_authority.workers = 1;
    let (mut forward_journal, mut forward_state) = memory_start(&p, &serial_authority);
    let forward_work = |m: CanonicalMapping, _: &AtomicBool, _: Instant| {
        Ok(if m.canonical() == rows[first].canonical() {
            [100, N as u32 - 120, 20]
        } else {
            [200, N as u32 - 230, 30]
        })
    };
    fixture_coordinate(
        &p,
        &serial_authority,
        &rows,
        &mut forward_journal,
        &mut forward_state,
        &forward_work,
        &|| Ok(false),
    )
    .unwrap();
    let ordered = [
        forward_state.committed[first],
        forward_state.committed[second],
    ];
    let forward = assembly::ordered_records(&ordered, &chosen).unwrap();
    let manifest = SourceManifest::new(GenerationMethod::SyntheticArithmetic, claim(), claim());
    let encode = |r: &[CanonicalOutcomeRecord]| {
        study_poker_engine::matchup_source::encode_candidate(
            &manifest,
            r,
            &mut SourceBudget::new(SourceLimits::ordinary()).unwrap(),
        )
        .unwrap()
    };
    assert_eq!(encode(&assembled), encode(&forward));
    assert_eq!(
        (assembled[0].counts().wins(), assembled[0].counts().ties()),
        (100, 20)
    );
    assert_eq!(
        (assembled[1].counts().wins(), assembled[1].counts().ties()),
        (200, 30)
    );
}

#[test]
fn unexpected_fallback_identity_cannot_release_another_credit_or_admit_work() {
    let _serial = SUITE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    reset_counters();
    for identity in [1, 2] {
        let rows = mappings();
        let p = fixture(&rows);
        let mut a = authority(&p);
        a.workers = 2;
        let (mut j, mut s) = memory_start(&p, &a);
        let probe = Probe {
            fallback: true,
            identity,
            ..Default::default()
        };
        let work = |m: CanonicalMapping, _: &AtomicBool, _: Instant| {
            if m.canonical() == rows[1].canonical() {
                probe.wait_for_fallback();
            }
            Ok([0, 0, N as u32])
        };
        let error = coordinate(
            &p,
            &a,
            &rows,
            &mut j,
            &mut s,
            &work,
            &|| Ok(false),
            Instant::now(),
            Some(&probe),
        )
        .unwrap_err();
        assert!(error.contains("unexpected worker/attempt/task identity"));
        assert!(probe.cancelled.load(Ordering::Acquire));
        assert_eq!(s.counters.admitted(), 3);
        assert_eq!(s.counters.committed(), 1);
        assert_eq!(s.counters.unknown(), 2);
        assert_eq!(s.counters.reserved_boards(), 3 * N);
        assert!(s.active.iter().all(Option::is_none));
        assert!(s.session_closed);
    }
}

#[test]
fn conserved_asymmetric_self_reversal_is_rejected_at_coordinator_handoff() {
    let _serial = SUITE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    reset_counters();
    let rows = mappings();
    let p = fixture(&rows);
    let mut a = authority(&p);
    a.scope = vec![rows.iter().position(|m| m.is_self_reversing()).unwrap()];
    a.attempts = 1;
    a.boards = N;
    let (mut j, mut s) = memory_start(&p, &a);
    assert!(
        fixture_coordinate(
            &p,
            &a,
            &rows,
            &mut j,
            &mut s,
            &|_, _, _| Ok([1, N as u32 - 1, 0]),
            &|| Ok(false)
        )
        .is_err()
    );
    assert_eq!(s.counters.committed(), 0);
    assert_eq!(s.counters.values[8], 1);
    let failure = j
        .store
        .bytes
        .as_chunks::<512>()
        .0
        .iter()
        .map(|b| Event::decode(b).unwrap())
        .find(|e| e.kind == 5)
        .unwrap();
    assert!(String::from_utf8_lossy(&failure.payload).contains("self reversal"));
}

#[test]
fn synthetic_start_rejected_by_execution_kind_before_inventory_or_dispatch() {
    let _serial = SUITE_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    reset_counters();
    let rows = mappings();
    let mut p = fixture(&rows);
    p.root = temp(105);
    let a = authority(&p);
    let (j, s) = real_root(&p.root, &p, &a);
    drop(j);
    let mut next = a.clone();
    next.session = 2;
    next.previous = s.authority;
    let authority_path = p.root.join("proposal.bin");
    persist_new(&authority_path, &next.encode()).unwrap();
    let before = std::fs::read(p.root.join("journal-1.bin")).unwrap();
    let error = run(vec![
        "start".into(),
        "--root".into(),
        p.root.to_str().unwrap().into(),
        "--authority".into(),
        authority_path.to_str().unwrap().into(),
    ])
    .unwrap_err();
    assert!(
        error.contains("execution scope/kind"),
        "wrong boundary: {error}"
    );
    assert_eq!(before, std::fs::read(p.root.join("journal-1.bin")).unwrap());
    assert_eq!(EXECUTIONS.load(Ordering::Relaxed), 0);
}
