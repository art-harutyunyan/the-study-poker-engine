//! Single authoritative writer. No computation is acknowledged before its fence.
use super::*;
use std::io::{Read, Seek, SeekFrom, Write};

pub(super) const FRAME: usize = 512;
const MAGIC: &[u8; 8] = b"TSP26JR\0";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Event {
    pub kind: u16,
    pub sequence: u64,
    pub session: u64,
    pub attempt: u64,
    pub ordinal: u32,
    pub key: u32,
    pub plan: Hash,
    pub previous: Hash,
    pub payload: Vec<u8>,
}
impl Event {
    pub fn new(kind: u16, session: u64, plan: Hash, payload: Vec<u8>) -> Self {
        Self {
            kind,
            sequence: 0,
            session,
            attempt: 0,
            ordinal: u32::MAX,
            key: u32::MAX,
            plan,
            previous: [0; 32],
            payload,
        }
    }
    pub fn task(mut self, attempt: u64, ordinal: usize, key: u32) -> Self {
        self.attempt = attempt;
        self.ordinal = ordinal as u32;
        self.key = key;
        self
    }
    pub fn encode(&self) -> Result<[u8; FRAME]> {
        self.validate_payload()?;
        let mut w = Encoder::default();
        w.raw(MAGIC);
        w.u16(1);
        w.u16(self.kind);
        w.u32(FRAME as u32);
        w.u64(self.sequence);
        w.u64(self.session);
        w.u64(self.attempt);
        w.u32(self.ordinal);
        w.u32(self.key);
        w.raw(&self.plan);
        w.raw(&self.previous);
        w.u16(self.payload.len() as u16);
        w.u16(0);
        w.raw(&self.payload);
        w.0.resize(480, 0);
        let digest = hash(b"the-study/p2.6/journal/v1\0", &[&w.0]);
        w.raw(&digest);
        w.0.try_into().map_err(|_| "event frame size".into())
    }
    pub fn decode(bytes: &[u8; FRAME]) -> Result<Self> {
        ensure(
            bytes[480..] == hash(b"the-study/p2.6/journal/v1\0", &[&bytes[..480]]),
            "journal checksum",
        )?;
        let mut r = Decoder::new(&bytes[..480]);
        ensure(
            r.take(8)? == MAGIC && r.u16()? == 1,
            "journal magic/version",
        )?;
        let kind = r.u16()?;
        ensure(r.u32()? == FRAME as u32, "journal length")?;
        let sequence = r.u64()?;
        let session = r.u64()?;
        let attempt = r.u64()?;
        let ordinal = r.u32()?;
        let key = r.u32()?;
        let plan = r.array()?;
        let previous = r.array()?;
        let len = r.u16()? as usize;
        ensure(
            r.u16()? == 0 && len <= 364,
            "journal payload length/reserved",
        )?;
        let payload = r.take(len)?.to_vec();
        ensure(
            r.take(364 - len)?.iter().all(|&b| b == 0),
            "journal padding",
        )?;
        let event = Self {
            kind,
            sequence,
            session,
            attempt,
            ordinal,
            key,
            plan,
            previous,
            payload,
        };
        event.validate_payload()?;
        Ok(event)
    }
    fn validate_payload(&self) -> Result<()> {
        ensure(
            self.payload.len() <= 364 && self.session > 0,
            "event bounds",
        )?;
        let task = (3..=5).contains(&self.kind);
        ensure(
            if task {
                self.attempt > 0 && self.ordinal != u32::MAX && self.key != u32::MAX
            } else {
                self.attempt == 0 && self.ordinal == u32::MAX && self.key == u32::MAX
            },
            "event task identity",
        )?;
        let mut r = Decoder::new(&self.payload);
        match self.kind {
            1 => {
                r.take(32)?;
                ensure((1..=3).contains(&r.u8()?), "run kind")?;
            }
            2 => {
                r.take(64)?;
                ensure((1..=16).contains(&r.u16()?), "worker count")?;
                r.u64()?;
                r.u64()?; // zero attempts/boards for assembly-only authority
                for _ in 0..5 {
                    ensure(r.u64()? > 0, "session limit")?;
                }
                r.fixed_text(128)?;
            }
            3 => {
                r.take(4)?;
                ensure(r.u64()? == N, "board reservation")?;
                ensure(r.u16()? < 16, "worker slot")?;
                let deadline = r.u64()?;
                let admitted = r.u64()?;
                let remaining = r.u64()?;
                ensure(admitted <= deadline && remaining > 0, "admission timing")?;
            }
            4 => {
                r.take(4)?;
                let w = r.u32()? as u64;
                let l = r.u32()? as u64;
                let t = r.u32()? as u64;
                ensure(
                    r.u32()? as u64 == N && w + l + t == N,
                    "complete conservation",
                )?;
                let start = r.u64()?;
                let end = r.u64()?;
                let elapsed = r.u64()?;
                ensure(
                    end >= start && elapsed == end - start && end != u64::MAX && r.u64()? == N,
                    "complete timing/count",
                )?;
            }
            5 => {
                ensure((1..=9).contains(&r.u8()?), "failure category")?;
                r.fixed_text(48)?;
                let board = r.boolean()?;
                let cards = r.take(5)?;
                ensure(
                    if board {
                        cards.iter().all(|&b| b < 52)
                            && (0..5).all(|i| !cards[..i].contains(&cards[i]))
                    } else {
                        cards == [0; 5]
                    },
                    "failure board",
                )?;
                let started = r.boolean()?;
                let known = r.boolean()?;
                let count = r.u64()?;
                ensure(count <= N && (known || count == 0), "failure progress")?;
                let start = r.u64()?;
                let end = r.u64()?;
                let elapsed = r.u64()?;
                ensure(
                    !started
                        || start == u64::MAX
                        || (end >= start && (elapsed == u64::MAX || elapsed == end - start)),
                    "failure timing",
                )?;
                ensure(r.u8()? <= 6, "limit kind")?;
                r.take(16)?;
                r.boolean()?;
                r.fixed_text(128)?;
            }
            6 => {
                ensure((1..=5).contains(&r.u8()?), "stop reason")?;
                r.u64()?;
                ensure(r.u8()? <= 6, "limit kind")?;
                r.take(16)?;
                Counters::decode(&mut r)?;
            }
            7 => {
                r.u64()?;
                Counters::decode(&mut r)?;
            }
            8 => {
                r.u64()?;
                ensure(r.u64()? % 512 == 0, "prefix offset")?;
                r.take(32)?;
                ensure(r.u64()? < 512, "tail length")?;
                r.take(32)?;
                ensure(r.u64()? <= 1, "opaque attempt")?;
                let boards = r.u64()?;
                ensure(boards == 0 || boards == N, "opaque boards")?;
                r.take(32)?;
            }
            9 => {
                safe_filename(&r.fixed_text(112)?)?;
                r.take(32)?;
            }
            10 => {
                safe_filename(&r.fixed_text(112)?)?;
                ensure(r.u64()? <= 564_504, "source length")?;
                r.take(64)?;
            }
            11 => {
                ensure((1..=3).contains(&r.u8()?), "terminal disposition")?;
                r.u64()?;
                Counters::decode(&mut r)?;
            }
            _ => return Err("unknown event kind".into()),
        }
        r.finish()
    }
}

/// Test stores inject failures at the same write/flush/sync/readback fence.
pub(super) trait Store {
    fn append(&mut self, bytes: &[u8]) -> Result<()>;
    fn flush(&mut self) -> Result<()>;
    fn sync(&mut self) -> Result<()>;
    fn readback(&mut self, offset: u64, bytes: &mut [u8]) -> Result<()>;
}
impl Store for File {
    fn append(&mut self, b: &[u8]) -> Result<()> {
        #[cfg(test)]
        tests::file_op();
        self.seek(SeekFrom::End(0)).map_err(err)?;
        self.write_all(b).map_err(err)
    }
    fn flush(&mut self) -> Result<()> {
        #[cfg(test)]
        tests::file_op();
        Write::flush(self).map_err(err)
    }
    fn sync(&mut self) -> Result<()> {
        #[cfg(test)]
        tests::file_op();
        self.sync_all().map_err(err)
    }
    fn readback(&mut self, offset: u64, b: &mut [u8]) -> Result<()> {
        #[cfg(test)]
        tests::file_op();
        self.seek(SeekFrom::Start(offset)).map_err(err)?;
        self.read_exact(b).map_err(err)
    }
}
pub(super) struct Journal<S: Store> {
    pub store: S,
    pub sequence: u64,
    pub previous: Hash,
    pub bytes: u64,
    pub frozen: bool,
    pub limit: u64,
    pub admission_limit: u64,
    pub io_ns: [u64; 4],
    pub io_calls: [u64; 4],
}
impl<S: Store> Journal<S> {
    pub fn new(store: S, sequence: u64, previous: Hash) -> Self {
        Self {
            store,
            sequence,
            previous,
            bytes: 0,
            frozen: false,
            limit: 64 * MIB,
            admission_limit: 64 * MIB,
            io_ns: [0; 4],
            io_calls: [0; 4],
        }
    }
    pub fn commit(&mut self, mut event: Event) -> Result<Event> {
        ensure(!self.frozen, "journal frozen")?;
        ensure(
            add(self.bytes, 512)?
                <= if event.kind == 3 {
                    self.admission_limit
                } else {
                    self.limit
                },
            "journal reserved capacity",
        )?;
        event.sequence = self.sequence.checked_add(1).ok_or("sequence overflow")?;
        event.previous = self.previous;
        let frame = event.encode()?;
        let result = (|| {
            self.observe(0, |s| s.append(&frame))?;
            self.observe(1, |s| s.flush())?;
            self.observe(2, |s| s.sync())?;
            let mut read = [0; FRAME];
            let offset = self.bytes;
            self.observe(3, |s| s.readback(offset, &mut read))?;
            ensure(read == frame, "journal readback")?;
            Event::decode(&read)?;
            Ok(())
        })();
        if let Err(e) = result {
            self.frozen = true;
            return Err(e);
        }
        self.sequence = event.sequence;
        self.previous = frame[480..].try_into().unwrap();
        self.bytes += FRAME as u64;
        Ok(event)
    }
    fn observe<T>(&mut self, stage: usize, call: impl FnOnce(&mut S) -> Result<T>) -> Result<T> {
        let started = Instant::now();
        let result = call(&mut self.store);
        self.io_ns[stage] = add(self.io_ns[stage], ns(started.elapsed()))?;
        self.io_calls[stage] = add(self.io_calls[stage], 1)?;
        result
    }
}

pub(super) struct RootLock {
    _file: File,
}
impl RootLock {
    pub fn acquire(root: &Path, shared: bool) -> Result<Self> {
        #[cfg(test)]
        tests::file_op();
        let f = OpenOptions::new()
            .read(true)
            .write(true)
            .open(root.join("lock"))
            .map_err(err)?;
        if shared {
            f.try_lock_shared().map_err(err)?
        } else {
            f.try_lock().map_err(err)?
        }
        Ok(Self { _file: f })
    }
}
pub(super) fn persist_new(path: &Path, bytes: &[u8]) -> Result<()> {
    #[cfg(test)]
    tests::file_op();
    let mut f = OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(path)
        .map_err(err)?;
    f.write_all(bytes).map_err(err)?;
    #[cfg(test)]
    tests::file_op();
    Write::flush(&mut f).map_err(err)?;
    #[cfg(test)]
    tests::file_op();
    f.sync_all().map_err(err)?;
    #[cfg(test)]
    tests::file_op();
    f.seek(SeekFrom::Start(0)).map_err(err)?;
    let mut copy = vec![0; bytes.len()];
    f.read_exact(&mut copy).map_err(err)?;
    ensure(copy == bytes, "file readback")
}
pub(super) fn read_bounded(path: &Path, max: u64) -> Result<Vec<u8>> {
    #[cfg(test)]
    tests::file_op();
    let f = File::open(path).map_err(err)?;
    ensure(f.metadata().map_err(err)?.len() <= max, "file size limit")?;
    let mut bytes = Vec::new();
    f.take(max + 1).read_to_end(&mut bytes).map_err(err)?;
    ensure(bytes.len() as u64 <= max, "file grew beyond limit")?;
    Ok(bytes)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Counters {
    pub values: [u64; 12],
    pub closed_wall: u64,
    pub reserved_wall: u64,
    pub published: bool,
    pub observation_unavailable: bool,
}
impl Counters {
    pub fn admitted(&self) -> u64 {
        self.values[0]
    }
    pub fn reserved_boards(&self) -> u64 {
        self.values[3]
    }
    pub fn committed(&self) -> u64 {
        self.values[7]
    }
    pub fn unknown(&self) -> u64 {
        self.values[10]
    }
    pub fn encode(&self, w: &mut Encoder) {
        for &v in &self.values {
            w.u64(v)
        }
        w.u64(self.closed_wall);
        w.u64(self.reserved_wall);
        w.u8(self.published as u8);
        w.u8(self.observation_unavailable as u8);
    }
    fn decode(r: &mut Decoder<'_>) -> Result<Self> {
        let mut values = [0; 12];
        for v in &mut values {
            *v = r.u64()?;
        }
        Ok(Self {
            values,
            closed_wall: r.u64()?,
            reserved_wall: r.u64()?,
            published: r.boolean()?,
            observation_unavailable: r.boolean()?,
        })
    }
}

#[derive(Clone, Debug)]
pub(super) struct Attempt {
    pub ordinal: usize,
    pub key: u32,
    pub terminal: bool,
    pub session: u64,
    pub worker: u16,
}
/// Bounded indexed ledger, with holes for opaque interrupted admissions.
#[derive(Clone, Debug)]
pub(super) struct Attempts(Vec<Option<Attempt>>);
impl Attempts {
    fn new(capacity: usize) -> Self {
        Self(Vec::with_capacity(capacity))
    }
    pub fn get(&self, id: &u64) -> Option<&Attempt> {
        self.0.get((*id).checked_sub(1)? as usize)?.as_ref()
    }
    fn get_mut(&mut self, id: &u64) -> Option<&mut Attempt> {
        self.0.get_mut((*id).checked_sub(1)? as usize)?.as_mut()
    }
    fn contains_key(&self, id: &u64) -> bool {
        self.get(id).is_some()
    }
    pub fn insert(&mut self, id: u64, a: Attempt) {
        let i = id as usize - 1;
        if self.0.len() <= i {
            self.0.resize(i + 1, None);
        }
        self.0[i] = Some(a);
    }
    pub fn remove(&mut self, id: &u64) {
        if let Some(v) = self.0.get_mut(*id as usize - 1) {
            *v = None;
        }
    }
    pub fn values(&self) -> impl Iterator<Item = &Attempt> {
        self.0.iter().flatten()
    }
    fn values_mut(&mut self) -> impl Iterator<Item = &mut Attempt> {
        self.0.iter_mut().flatten()
    }
    pub fn payload_bytes(&self) -> usize {
        self.0.capacity() * size_of::<Option<Attempt>>()
    }
}
#[derive(Clone, Debug)]
pub(super) struct Projection {
    pub counters: Counters,
    pub committed: Vec<Option<[u32; 3]>>,
    pub attempts: Attempts,
    pub sequence: u64,
    pub previous: Hash,
    pub session: u64,
    pub session_closed: bool,
    pub authority: Hash,
    pub scope: Vec<usize>,
    pub session_admitted: u64,
    pub session_cap: u64,
    pub initialized: bool,
    pub assembly: Option<(String, Hash)>,
    pub published: Option<(String, Hash, Hash, u64)>,
    pub active: [Option<u64>; 16],
    pub last_segment: u64,
}
impl Projection {
    pub fn outstanding_attempts(&self) -> usize {
        self.attempts.values().filter(|a| !a.terminal).count()
    }
    pub fn new(plan: &Plan) -> Self {
        let mut counters = Counters::default();
        counters.values[11] = plan.scope.len() as u64;
        Self {
            counters,
            committed: vec![None; plan.rows.len()],
            attempts: Attempts::new(plan.limits.attempts as usize),
            sequence: 0,
            previous: [0; 32],
            session: 0,
            session_closed: true,
            authority: [0; 32],
            scope: Vec::new(),
            session_admitted: 0,
            session_cap: 0,
            initialized: false,
            assembly: None,
            published: None,
            active: [None; 16],
            last_segment: 0,
        }
    }
    pub fn apply(
        &mut self,
        event: &Event,
        plan: &Plan,
        authority: Option<&Authority>,
    ) -> Result<()> {
        ensure(
            event.plan == plan.id()
                && event.sequence == self.sequence + 1
                && event.previous == self.previous,
            "journal chain",
        )?;
        event.validate_payload()?;
        let mut r = Decoder::new(&event.payload);
        if (3..=5).contains(&event.kind) {
            ensure(
                event.session == self.session && !self.session_closed,
                "task session",
            )?;
            let ordinal = event.ordinal as usize;
            ensure(
                self.scope.binary_search(&ordinal).is_ok()
                    && plan
                        .rows
                        .get(ordinal)
                        .is_some_and(|row| row.key == event.key),
                "task scope/key",
            )?;
        }
        match event.kind {
            1 => {
                ensure(
                    !self.initialized && event.sequence == 1,
                    "duplicate initialization",
                )?;
                ensure(
                    r.array::<32>()? == plan.inventory_id() && r.u8()? == plan.kind,
                    "initial plan inventory",
                )?;
                self.initialized = true;
                self.last_segment = event.session;
            }
            2 => {
                ensure(
                    self.initialized
                        && self.session_closed
                        && event.session > self.session
                        && event.session == self.last_segment,
                    "session transition",
                )?;
                let a = authority.ok_or("missing retained authority")?;
                a.validate(plan, self)?;
                ensure(
                    a.session == event.session
                        && r.array::<32>()? == a.id()
                        && r.array::<32>()? == a.scope_id(),
                    "authority identity",
                )?;
                ensure(event.payload == a.open_payload(), "authority limits")?;
                self.authority = a.id();
                self.scope = a.scope.clone();
                self.session = a.session;
                self.session_closed = false;
                self.session_admitted = 0;
                self.session_cap = a.attempts;
                self.counters.reserved_wall = add(self.counters.reserved_wall, a.wall)?;
            }
            3 => {
                let authority = authority.ok_or("admission authority")?;
                ensure(
                    self.counters.values[0].checked_add(1) == Some(event.attempt)
                        && event.attempt <= 131_072
                        && !self.attempts.contains_key(&event.attempt),
                    "duplicate/nonsequential admission",
                )?;
                ensure(
                    self.committed[event.ordinal as usize].is_none()
                        && !self.active.iter().flatten().any(|id| {
                            self.attempts.get(id).unwrap().ordinal == event.ordinal as usize
                        }),
                    "outstanding/committed task",
                )?;
                ensure(self.session_admitted < self.session_cap, "attempt capacity")?;
                ensure(
                    r.take(4)? == plan.rows[event.ordinal as usize].tuple,
                    "admission tuple",
                )?;
                r.u64()?;
                let worker = r.u16()?;
                ensure(
                    worker < authority.workers
                        && self.scope.get(self.session_admitted as usize)
                            == Some(&(event.ordinal as usize))
                        && self.active[worker as usize].is_none()
                        && self.active.iter().flatten().count() < authority.workers as usize,
                    "worker credit/ordinal order",
                )?;
                self.attempts.insert(
                    event.attempt,
                    Attempt {
                        ordinal: event.ordinal as usize,
                        key: event.key,
                        terminal: false,
                        session: event.session,
                        worker,
                    },
                );
                self.session_admitted += 1;
                self.active[worker as usize] = Some(event.attempt);
                self.counters.values[0] = add(self.counters.values[0], 1)?;
                self.counters.values[3] = add(self.counters.values[3], N)?;
            }
            4 | 5 => {
                let a = self
                    .attempts
                    .get(&event.attempt)
                    .ok_or("terminal without admission")?;
                ensure(
                    !a.terminal
                        && a.ordinal == event.ordinal as usize
                        && a.key == event.key
                        && a.session == event.session,
                    "conflicting terminal",
                )?;
                if event.kind == 4 {
                    ensure(r.take(4)? == plan.rows[a.ordinal].tuple, "completion tuple")?;
                    let w = r.u32()?;
                    let l = r.u32()?;
                    let t = r.u32()?;
                    ensure(
                        !plan.rows[a.ordinal].self_reversing || w == l,
                        "self reversal",
                    )?;
                    ensure(self.committed[a.ordinal].is_none(), "duplicate completion")?;
                    self.committed[a.ordinal] = Some([w, l, t]);
                    for i in [1, 5, 6, 7] {
                        self.counters.values[i] = add(self.counters.values[i], 1)?;
                    }
                    self.counters.values[4] = add(self.counters.values[4], N)?;
                    self.counters.values[11] -= 1;
                } else {
                    let category = r.u8()?;
                    r.fixed_text(48)?;
                    r.boolean()?;
                    r.take(5)?;
                    let started = r.boolean()?;
                    let known = r.boolean()?;
                    let count = r.u64()?;
                    if started {
                        self.counters.values[1] = add(self.counters.values[1], 1)?;
                    }
                    if known {
                        self.counters.values[4] = add(self.counters.values[4], count)?;
                    }
                    let i = if category == 8 && !started && !known {
                        self.counters.values[2] = add(self.counters.values[2], 1)?;
                        10
                    } else if category == 5 {
                        9
                    } else {
                        8
                    };
                    self.counters.values[i] = add(self.counters.values[i], 1)?;
                }
                let attempt = self.attempts.get_mut(&event.attempt).unwrap();
                attempt.terminal = true;
                self.active[attempt.worker as usize] = None;
            }
            6 | 7 => {
                ensure(
                    event.session == self.session && !self.session_closed,
                    "session close",
                )?;
                if event.kind == 6 {
                    r.u8()?;
                }
                let elapsed = r.u64()?;
                if event.kind == 6 {
                    r.take(17)?;
                }
                ensure(
                    !self
                        .attempts
                        .values()
                        .any(|a| a.session == event.session && !a.terminal),
                    "unclosed attempts",
                )?;
                if event.kind == 7 {
                    ensure(
                        self.scope.iter().all(|&i| self.committed[i].is_some()),
                        "incomplete scope",
                    )?;
                }
                let mut expected = self.counters.clone();
                expected.closed_wall = add(expected.closed_wall, elapsed)?;
                ensure(Counters::decode(&mut r)? == expected, "counter projection")?;
                self.counters = expected;
                self.session_closed = true;
            }
            8 => {
                ensure(
                    self.initialized && event.session > self.last_segment,
                    "recovery transition",
                )?;
                let old = r.u64()?;
                r.u64()?;
                let prefix = r.array::<32>()?;
                r.u64()?;
                r.take(32)?;
                let debit = r.u64()?;
                let boards = r.u64()?;
                let auth = r.array::<32>()?;
                let a = authority.ok_or("recovery authority")?;
                a.validate(plan, self)?;
                ensure(
                    old == self.last_segment
                        && prefix == self.previous
                        && a.id() == auth
                        && a.session == event.session,
                    "recovery linkage",
                )?;
                ensure(
                    (debit == 0 && boards == 0)
                        || (debit == 1
                            && boards == N
                            && old == self.session
                            && self.session_admitted < self.session_cap),
                    "opaque debit",
                )?;
                for attempt in self.attempts.values_mut().filter(|a| !a.terminal) {
                    attempt.terminal = true;
                    self.counters.values[2] = add(self.counters.values[2], 1)?;
                    self.counters.values[10] = add(self.counters.values[10], 1)?;
                }
                self.counters.values[0] = add(self.counters.values[0], debit)?;
                self.session_admitted = add(self.session_admitted, debit)?;
                self.counters.values[3] = add(self.counters.values[3], boards)?;
                self.counters.values[2] = add(self.counters.values[2], debit)?;
                self.counters.values[10] = add(self.counters.values[10], debit)?;
                self.counters.observation_unavailable = true;
                self.active = [None; 16];
                self.last_segment = event.session;
                self.session_closed = true;
                // SessionOpened consumes this recovery authority; the old chain identity stays intact.
            }
            9 => {
                ensure(
                    self.counters.values[7] == plan.rows.len() as u64 && plan.kind == 3,
                    "assembly incomplete/non-genuine",
                )?;
                self.assembly = Some((r.fixed_text(112)?, r.array()?));
            }
            10 => {
                let name = r.fixed_text(112)?;
                let size = r.u64()?;
                let content = r.array()?;
                let identity = r.array()?;
                ensure(
                    self.assembly.as_ref() == Some(&(name.clone(), identity))
                        && self.published.is_none(),
                    "publication association",
                )?;
                self.published = Some((name, identity, content, size));
                self.counters.published = true;
            }
            11 => {
                let disposition = r.u8()?;
                r.u64()?;
                ensure(
                    disposition != 1 || self.published.is_some(),
                    "success without publication",
                )?;
                ensure(
                    Counters::decode(&mut r)? == self.counters,
                    "terminal counters",
                )?;
            }
            _ => return Err("event kind".into()),
        }
        self.sequence = event.sequence;
        self.previous = event.encode()?[480..].try_into().unwrap();
        Ok(())
    }
}
