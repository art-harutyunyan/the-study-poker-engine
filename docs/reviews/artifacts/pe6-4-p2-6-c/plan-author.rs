#![allow(dead_code)]
//! Private offline generator. Files record approvals; they cannot grant them.
#[path = "C:/Arthur/Repos/Poker/the-study-poker-engine/src/generation/assembly.rs"] mod assembly;
#[path = "C:/Arthur/Repos/Poker/the-study-poker-engine/src/generation/journal.rs"] mod journal;
#[cfg(test)]
mod tests;
use journal::{Event, Journal, Projection, RootLock, Store, persist_new, read_bounded};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use study_poker_engine::matchup_outcomes::{CanonicalOutcomeRecord, ExactOutcomeCounts};
use study_poker_engine::{
    equity::{EquityControl, EquityError, exact_equity},
    game::Position,
    matchup_source::{
        GenerationMethod, ImplementationClaim, SourceBudget, SourceInventory, SourceLimits,
        SourceManifest,
    },
    matchup_symmetry::{CanonicalCatalog, CanonicalMapping, StructuralBudget},
};
type Result<T> = std::result::Result<T, String>;
type Hash = [u8; 32];
const N: u64 = 1_712_304;
const COUNT: usize = 47_008;
const MIB: u64 = 1 << 20;
const MAX_ROOT: u64 = 96 * MIB;
const HELP: &str = "Offline payoff generator: plan --input FILE; prepare --proposal FILE --root NEW --authority FILE; status --root ROOT; recover|start|resume|assemble --root ROOT --authority FILE; cancel --root ROOT --session ID. No implicit calculations. Genuine start/resume require separately approved committed release build, plan and session authority. No automatic retries. Cooperative controls only.";
fn ensure(c: bool, m: &str) -> Result<()> {
    if c { Ok(()) } else { Err(m.into()) }
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or_else(|| "counter overflow".into())
}
fn hash(domain: &[u8], parts: &[&[u8]]) -> Hash {
    #[cfg(test)]
    tests::charge_hash(domain.len() + parts.iter().map(|p| p.len()).sum::<usize>());
    let mut h = Sha256::new();
    h.update(domain);
    for p in parts {
        h.update(p);
    }
    h.finalize().into()
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn ns(d: Duration) -> u64 {
    d.as_nanos().min(u64::MAX as u128 - 1) as u64
}
fn safe_filename(s: &str) -> Result<()> {
    ensure(
        !s.is_empty()
            && s.len() <= 112
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
            && s != "."
            && s != "..",
        "unsafe filename",
    )
}
#[derive(Default)]
struct Encoder(Vec<u8>);
impl Encoder {
    fn raw(&mut self, b: &[u8]) {
        self.0.extend_from_slice(b)
    }
    fn u8(&mut self, v: u8) {
        self.0.push(v)
    }
    fn u16(&mut self, v: u16) {
        self.raw(&v.to_le_bytes())
    }
    fn u32(&mut self, v: u32) {
        self.raw(&v.to_le_bytes())
    }
    fn u64(&mut self, v: u64) {
        self.raw(&v.to_le_bytes())
    }
    fn text(&mut self, s: &str) {
        self.u16(s.len() as u16);
        self.raw(s.as_bytes())
    }
    fn fixed(&mut self, s: &str, k: usize) -> Result<()> {
        ensure(s.len() <= k && k <= 255, "text bound")?;
        self.u8(s.len() as u8);
        self.raw(s.as_bytes());
        self.0.resize(self.0.len() + k - s.len(), 0);
        Ok(())
    }
}
struct Decoder<'a> {
    bytes: &'a [u8],
    offset: usize,
}
impl<'a> Decoder<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.offset.checked_add(n).ok_or("length overflow")?;
        let out = self.bytes.get(self.offset..end).ok_or("truncated input")?;
        self.offset = end;
        Ok(out)
    }
    fn array<const K: usize>(&mut self) -> Result<[u8; K]> {
        Ok(self.take(K)?.try_into().unwrap())
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.array()?))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.array()?))
    }
    fn boolean(&mut self) -> Result<bool> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("boolean".into()),
        }
    }
    fn text(&mut self, max: usize) -> Result<String> {
        let n = self.u16()? as usize;
        ensure(n <= max, "text bound")?;
        std::str::from_utf8(self.take(n)?)
            .map(str::to_owned)
            .map_err(err)
    }
    fn fixed_text(&mut self, k: usize) -> Result<String> {
        let n = self.u8()? as usize;
        ensure(n <= k, "text length")?;
        let b = self.take(k)?;
        ensure(b[n..].iter().all(|&b| b == 0), "text padding")?;
        std::str::from_utf8(&b[..n]).map(str::to_owned).map_err(err)
    }
    fn finish(&self) -> Result<()> {
        ensure(self.offset == self.bytes.len(), "trailing input")
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    tuple: [u8; 4],
    key: u32,
    orbit: u8,
    self_reversing: bool,
}
impl Row {
    fn from_mapping(m: &CanonicalMapping) -> Self {
        Self {
            tuple: m.canonical().tuple(),
            key: m.canonical().key(),
            orbit: m.orbit_size() as u8,
            self_reversing: m.is_self_reversing(),
        }
    }
}
#[derive(Clone, Debug)]
struct Limits {
    attempts: u64,
    boards: u64,
    task_wall: u64,
    wall: u64,
    data: u64,
    stack: u64,
    disk: u64,
}
impl Limits {
    fn encode(&self, w: &mut Encoder) {
        for v in [
            self.attempts,
            self.boards,
            self.task_wall,
            self.wall,
            self.data,
            self.stack,
            self.disk,
        ] {
            w.u64(v)
        }
    }
    fn decode(r: &mut Decoder<'_>) -> Result<Self> {
        Ok(Self {
            attempts: r.u64()?,
            boards: r.u64()?,
            task_wall: r.u64()?,
            wall: r.u64()?,
            data: r.u64()?,
            stack: r.u64()?,
            disk: r.u64()?,
        })
    }
    fn validate(&self) -> Result<()> {
        ensure(
            self.attempts > 0
                && self.attempts <= 131_072
                && self.boards == self.attempts.checked_mul(N).ok_or("board overflow")?,
            "attempt/board limits",
        )?;
        ensure(
            self.task_wall > 0
                && self.wall >= self.task_wall
                && self.wall < u64::MAX
                && self.data > 0
                && self.data <= 64 * MIB
                && self.stack > 0
                && self.stack <= 32 * MIB
                && self.disk > 0
                && self.disk <= MAX_ROOT,
            "resource limits",
        )
    }
}
#[derive(Debug)]
struct Plan {
    kind: u8,
    generator: ImplementationClaim,
    evaluator: ImplementationClaim,
    rows: Vec<Row>,
    scope: Vec<usize>,
    root: PathBuf,
    initial_workers: u16,
    max_workers: u16,
    limits: Limits,
    extensions: bool,
    approval: String,
    identity: std::sync::OnceLock<Hash>,
    inventory_identity: std::sync::OnceLock<Hash>,
}
impl Clone for Plan {
    fn clone(&self) -> Self {
        Self {
            kind: self.kind,
            generator: self.generator,
            evaluator: self.evaluator,
            rows: self.rows.clone(),
            scope: self.scope.clone(),
            root: self.root.clone(),
            initial_workers: self.initial_workers,
            max_workers: self.max_workers,
            limits: self.limits.clone(),
            extensions: self.extensions,
            approval: self.approval.clone(),
            identity: Default::default(),
            inventory_identity: Default::default(),
        }
    }
}
fn claim_encode(w: &mut Encoder, c: &ImplementationClaim) {
    w.text(c.id());
    w.text(c.version());
    w.raw(c.revision());
}
fn claim_decode(r: &mut Decoder<'_>) -> Result<ImplementationClaim> {
    let id = r.text(64)?;
    let v = r.text(32)?;
    let rev = r.take(40)?;
    ImplementationClaim::new(&id, &v, std::str::from_utf8(rev).map_err(err)?).map_err(err)
}
impl Plan {
    fn validate(&self) -> Result<()> {
        self.limits.validate()?;
        ensure(
            self.limits.data >= self.required_data()?,
            "scoped data reservation",
        )?;
        ensure(
            (1..=3).contains(&self.kind) && !self.rows.is_empty() && self.rows.len() <= COUNT,
            "plan kind/count",
        )?;
        if self.kind != 1 {
            ensure(self.rows.len() == COUNT, "complete inventory required")?;
        }
        ensure(
            self.initial_workers > 0
                && self.initial_workers <= self.max_workers
                && self.max_workers <= 16,
            "plan workers",
        )?;
        ensure(
            self.limits.stack >= self.max_workers as u64 * 2 * MIB,
            "stack reservations",
        )?;
        ensure(
            self.root.is_absolute()
                && self.root.to_str().is_some_and(|s| s.len() <= 1024)
                && !self.root.components().any(|c| {
                    matches!(
                        c,
                        std::path::Component::ParentDir | std::path::Component::CurDir
                    )
                }),
            "normalized absolute root",
        )?;
        ensure(
            !self.approval.is_empty() && self.approval.len() <= 128,
            "approval reference",
        )?;
        validate_scope(&self.scope, self.rows.len())?;
        ensure(
            self.scope.len() as u64 <= self.limits.attempts,
            "scope capacity",
        )?;
        if self.kind == 3 {
            ensure(self.scope.len() == COUNT, "complete scope")?;
        }
        ensure(
            self.rows.windows(2).all(|x| x[0].tuple < x[1].tuple),
            "inventory ordering",
        )?;
        for r in &self.rows {
            ensure(
                [6, 8, 12, 24, 48].contains(&r.orbit)
                    && r.tuple.iter().all(|&v| v < 52)
                    && r.tuple[0] < r.tuple[1]
                    && r.tuple[2] < r.tuple[3]
                    && (0..4).all(|i| !r.tuple[..i].contains(&r.tuple[i])),
                "inventory row",
            )?;
        }
        Ok(())
    }
    fn inventory_bytes(&self) -> Vec<u8> {
        let mut w = Encoder::default();
        for r in &self.rows {
            w.raw(&r.tuple);
            w.u32(r.key);
            w.u8(r.orbit);
            w.u8(r.self_reversing as u8);
        }
        w.0
    }
    // Reserve simultaneous live/transaction/assembly payloads before allocation.
    // Allocator, standard-channel and thread runtime overhead is not RSS evidence.
    fn required_data(&self) -> Result<u64> {
        let rows = self.rows.len() as u64;
        let row_bytes = (size_of::<Row>()
            + size_of::<Option<[u32; 3]>>()
            + size_of::<CanonicalMapping>()
            + 3 * size_of::<CanonicalOutcomeRecord>()
            + 3 * size_of::<usize>()) as u64;
        let attempts = 2 * 131_072 * size_of::<Option<journal::Attempt>>() as u64;
        add(
            add(6 * MIB, rows.checked_mul(row_bytes).ok_or("data overflow")?)?,
            attempts,
        )
    }
    fn inventory_id(&self) -> Hash {
        *self
            .inventory_identity
            .get_or_init(|| hash(b"the-study/p2.6/inventory/v1\0", &[&self.inventory_bytes()]))
    }
    fn encode(&self) -> Vec<u8> {
        let mut w = Encoder::default();
        w.raw(b"TSP26PL\0");
        w.u16(1);
        w.u8(self.kind);
        claim_encode(&mut w, &self.generator);
        claim_encode(&mut w, &self.evaluator);
        for _ in 0..8 {
            w.raw(&[1, 0, 1, 0, 0, 0, 0, 0]);
        }
        w.raw(&[1, 0, 0, 0, 0, 0]);
        w.u32(N as u32);
        w.u32(self.rows.len() as u32);
        w.raw(&self.inventory_bytes());
        w.raw(&self.inventory_id());
        let mut bits = vec![0u8; self.rows.len().div_ceil(8)];
        for &i in &self.scope {
            bits[i / 8] |= 1 << (i % 8);
        }
        w.raw(&bits);
        w.text(self.root.to_str().unwrap_or(""));
        w.u16(self.initial_workers);
        w.u16(self.max_workers);
        self.limits.encode(&mut w);
        w.u8(0);
        w.u8(self.extensions as u8);
        w.text(&self.approval);
        w.0
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        ensure(bytes.len() <= MIB as usize, "plan bytes")?;
        let mut r = Decoder::new(bytes);
        ensure(
            r.take(8)? == b"TSP26PL\0" && r.u16()? == 1,
            "plan magic/version",
        )?;
        let kind = r.u8()?;
        let generator = claim_decode(&mut r)?;
        let evaluator = claim_decode(&mut r)?;
        for _ in 0..8 {
            ensure(r.take(8)? == [1, 0, 1, 0, 0, 0, 0, 0], "rule identity")?;
        }
        ensure(
            r.take(6)? == [1, 0, 0, 0, 0, 0] && r.u32()? == N as u32,
            "source version/N",
        )?;
        let count = r.u32()? as usize;
        ensure(count > 0 && count <= COUNT, "inventory count")?;
        let mut rows = Vec::with_capacity(count);
        for _ in 0..count {
            rows.push(Row {
                tuple: r.array()?,
                key: r.u32()?,
                orbit: r.u8()?,
                self_reversing: r.boolean()?,
            });
        }
        let inventory_id = r.array::<32>()?;
        let bits = r.take(count.div_ceil(8))?;
        ensure(
            (count..bits.len() * 8).all(|i| bits[i / 8] & (1 << (i % 8)) == 0),
            "bitmap reserved bits",
        )?;
        let scope = (0..count)
            .filter(|&i| bits[i / 8] & (1 << (i % 8)) != 0)
            .collect();
        let root = PathBuf::from(r.text(1024)?);
        let initial_workers = r.u16()?;
        let max_workers = r.u16()?;
        let limits = Limits::decode(&mut r)?;
        ensure(r.u8()? == 0, "automatic retry prohibited")?;
        let extensions = r.boolean()?;
        let approval = r.text(128)?;
        r.finish()?;
        let p = Self {
            kind,
            generator,
            evaluator,
            rows,
            scope,
            root,
            initial_workers,
            max_workers,
            limits,
            extensions,
            approval,
            identity: Default::default(),
            inventory_identity: Default::default(),
        };
        p.validate()?;
        ensure(p.inventory_id() == inventory_id, "inventory digest")?;
        Ok(p)
    }
    fn id(&self) -> Hash {
        *self
            .identity
            .get_or_init(|| hash(b"the-study/p2.6/plan/v1\0", &[&self.encode()]))
    }
}
fn validate_scope(s: &[usize], count: usize) -> Result<()> {
    ensure(
        !s.is_empty()
            && s.len() <= count
            && s.iter().all(|&i| i < count)
            && s.windows(2).all(|w| w[0] < w[1]),
        "invalid scope",
    )
}
#[derive(Clone, Debug)]
struct Authority {
    plan: Hash,
    session: u64,
    previous: Hash,
    scope: Vec<usize>,
    workers: u16,
    attempts: u64,
    boards: u64,
    wall: u64,
    task_wall: u64,
    data: u64,
    stack: u64,
    disk: u64,
    retries: Vec<usize>,
    approval: String,
}
impl Authority {
    fn encode(&self) -> Vec<u8> {
        let mut w = Encoder::default();
        w.raw(b"TSP26AU\0");
        w.u16(1);
        w.raw(&self.plan);
        w.u64(self.session);
        w.raw(&self.previous);
        w.u32(self.scope.len() as u32);
        for &i in &self.scope {
            w.u32(i as u32);
        }
        w.u16(self.workers);
        for v in [
            self.attempts,
            self.boards,
            self.wall,
            self.task_wall,
            self.data,
            self.stack,
            self.disk,
        ] {
            w.u64(v)
        }
        w.u32(self.retries.len() as u32);
        for &i in &self.retries {
            w.u32(i as u32);
        }
        w.text(&self.approval);
        w.0
    }
    fn decode(b: &[u8]) -> Result<Self> {
        ensure(b.len() <= MIB as usize, "authority size")?;
        let mut r = Decoder::new(b);
        ensure(
            r.take(8)? == b"TSP26AU\0" && r.u16()? == 1,
            "authority version",
        )?;
        let plan = r.array()?;
        let session = r.u64()?;
        let previous = r.array()?;
        let count = r.u32()? as usize;
        ensure(count <= COUNT, "authority scope")?;
        let mut scope = Vec::with_capacity(count);
        for _ in 0..count {
            scope.push(r.u32()? as usize);
        }
        let workers = r.u16()?;
        let attempts = r.u64()?;
        let boards = r.u64()?;
        let wall = r.u64()?;
        let task_wall = r.u64()?;
        let data = r.u64()?;
        let stack = r.u64()?;
        let disk = r.u64()?;
        let count = r.u32()? as usize;
        ensure(count <= COUNT, "retry scope")?;
        let mut retries = Vec::with_capacity(count);
        for _ in 0..count {
            retries.push(r.u32()? as usize);
        }
        let approval = r.text(128)?;
        r.finish()?;
        Ok(Self {
            plan,
            session,
            previous,
            scope,
            workers,
            attempts,
            boards,
            wall,
            task_wall,
            data,
            stack,
            disk,
            retries,
            approval,
        })
    }
    fn id(&self) -> Hash {
        hash(b"the-study/p2.6/authority/v1\0", &[&self.encode()])
    }
    fn scope_id(&self) -> Hash {
        let mut w = Encoder::default();
        for &i in &self.scope {
            w.u32(i as u32);
        }
        hash(b"the-study/p2.6/scope/v1\0", &[&w.0])
    }
    fn open_payload(&self) -> Vec<u8> {
        let mut w = Encoder::default();
        w.raw(&self.id());
        w.raw(&self.scope_id());
        w.u16(self.workers);
        for v in [
            self.attempts,
            self.boards,
            self.wall,
            self.task_wall,
            self.data,
            self.stack,
            self.disk,
        ] {
            w.u64(v)
        }
        w.fixed(&self.approval, 128).expect("validated approval");
        w.0
    }
    fn validate(&self, p: &Plan, s: &Projection) -> Result<()> {
        ensure(
            self.plan == p.id()
                && self.session > s.session
                && self.session >= s.last_segment
                && self.session <= 16
                && self.previous == s.authority,
            "authority chain",
        )?;
        if self.scope.is_empty() {
            ensure(
                self.attempts == 0 && self.boards == 0 && s.committed.iter().all(Option::is_some),
                "assembly-only authority requires complete commits",
            )?;
        } else {
            validate_scope(&self.scope, p.rows.len())?;
        }
        ensure(
            self.scope
                .iter()
                .all(|i| p.scope.binary_search(i).is_ok() && s.committed[*i].is_none()),
            "authority scope/committed",
        )?;
        ensure(
            self.workers > 0
                && self.workers <= p.max_workers
                && self.attempts == self.scope.len() as u64
                && self.boards == self.attempts.checked_mul(N).ok_or("board overflow")?,
            "authority limits",
        )?;
        ensure(
            self.wall >= self.task_wall
                && self.task_wall > 0
                && self.wall < u64::MAX
                && self.data > 0
                && self.data <= p.limits.data
                && self.data >= p.required_data()?
                && self.stack >= self.workers as u64 * 2 * MIB
                && self.stack <= p.limits.stack
                && self.disk > 0
                && self.disk <= p.limits.disk
                && !self.approval.is_empty()
                && self.approval.len() <= 128,
            "authority resources",
        )?;
        if !p.extensions || s.session == 0 {
            ensure(
                add(s.counters.values[0], self.attempts)? <= p.limits.attempts
                    && add(s.counters.reserved_wall, self.wall)? <= p.limits.wall
                    && self.task_wall <= p.limits.task_wall,
                "original cumulative limits",
            )?;
        }
        ensure(
            self.retries.windows(2).all(|w| w[0] < w[1])
                && self.retries.iter().all(|i| self.scope.contains(i)),
            "retry set",
        )?;
        for &i in &self.scope {
            ensure(
                s.attempts.values().any(|a| a.ordinal == i) == self.retries.contains(&i),
                "explicit retry authority required",
            )?;
        }
        Ok(())
    }
}

fn initialize(p: &Plan, cap: u64, duration: Duration) -> Result<SourceInventory> {
    let retained = (p.rows.capacity() * size_of::<Row>() + p.scope.capacity() * size_of::<usize>())
        as u64
        + 2 * MIB;
    let available = cap
        .checked_sub(retained)
        .ok_or("initialization data limit")? as usize;
    let mut structural =
        StructuralBudget::new(1_624_350, 4_512_768, duration, available).map_err(err)?;
    let mut limits = SourceLimits::ordinary();
    limits.scoped_bytes = available;
    limits.duration = duration;
    let mut source = SourceBudget::new(limits).map_err(err)?;
    let catalog = CanonicalCatalog::build(&mut structural).map_err(err)?;
    let inventory =
        SourceInventory::prepare(&catalog, &mut structural, &mut source).map_err(err)?;
    ensure(
        inventory.mappings().len() == p.rows.len()
            && inventory
                .mappings()
                .iter()
                .zip(&p.rows)
                .all(|(m, r)| Row::from_mapping(m) == *r),
        "sealed inventory mismatch",
    )?;
    Ok(inventory)
}
struct Replay {
    state: Projection,
    tail: Vec<u8>,
    tail_session: u64,
    prefix_bytes: u64,
}
#[derive(Clone)]
struct Boundary {
    session: u64,
    prefix: u64,
    tail: Vec<u8>,
    digest: Hash,
}
fn scan_segment<R: std::io::Read>(
    reader: &mut R,
    len: u64,
    session: u64,
    p: &Plan,
    a: &Authority,
    state: &mut Projection,
    previous: Option<&Boundary>,
) -> Result<Boundary> {
    ensure(len <= 64 * MIB, "segment length")?;
    ensure(a.session == session, "segment authority session")?;
    a.validate(p, state)?;
    if let Some(old) = previous {
        ensure(session > old.session, "segment order")?;
        ensure(
            len >= 512 || old.tail.is_empty(),
            "unlinked torn predecessor before empty/partial successor; continuation blocked; consumption uncertain up to approved scope",
        )?;
    }
    let frames = len / 512;
    for index in 0..frames {
        let mut bytes = [0; 512];
        reader.read_exact(&mut bytes).map_err(err)?;
        let e = Event::decode(&bytes)?;
        ensure(e.session == session, "segment event session")?;
        if index == 0
            && let Some(old) = previous
        {
            ensure(e.kind == 8, "missing recovery boundary")?;
            let mut r = Decoder::new(&e.payload);
            ensure(
                r.u64()? == old.session
                    && r.u64()? == old.prefix
                    && r.array::<32>()? == old.digest
                    && r.u64()? == old.tail.len() as u64
                    && r.array::<32>()? == hash(b"the-study/p2.6/tail/v1\0", &[&old.tail]),
                "tail linkage",
            )?;
        }
        state.apply(&e, p, Some(a))?;
    }
    let mut tail = vec![0; (len % 512) as usize];
    reader.read_exact(&mut tail).map_err(err)?;
    state.last_segment = session;
    Ok(Boundary {
        session,
        prefix: frames * 512,
        tail,
        digest: state.previous,
    })
}
fn replay(root: &Path, p: &Plan) -> Result<Replay> {
    let mut paths = Vec::new();
    let mut authorities = Vec::new();
    for entry in std::fs::read_dir(root).map_err(err)? {
        let entry = entry.map_err(err)?;
        let name = entry.file_name();
        let name = name.to_str().ok_or("non UTF8 root entry")?;
        if let Some(id) = name
            .strip_prefix("journal-")
            .and_then(|s| s.strip_suffix(".bin"))
        {
            let id = id.parse::<u64>().map_err(err)?;
            ensure(format!("journal-{id}.bin") == name, "segment spelling")?;
            paths.push((id, entry.path()));
        }
        if let Some(id) = name
            .strip_prefix("authority-")
            .and_then(|s| s.strip_suffix(".bin"))
        {
            authorities.push(id.parse::<u64>().map_err(err)?);
        }
    }
    paths.sort_by_key(|x| x.0);
    authorities.sort();
    ensure(
        !paths.is_empty()
            && paths.len() <= 16
            && paths.iter().map(|x| x.0).collect::<Vec<_>>() == authorities,
        "missing/excess segment or authority; continuation blocked",
    )?;
    let mut state = Projection::new(p);
    let mut previous: Option<Boundary> = None;
    let mut total = 0;
    for (session, path) in paths {
        let mut file = File::open(path).map_err(err)?;
        let len = file.metadata().map_err(err)?.len();
        total = add(total, len)?;
        ensure(total <= 64 * MIB, "journal disk limit")?;
        let a = Authority::decode(&read_bounded(
            &root.join(format!("authority-{session}.bin")),
            MIB,
        )?)?;
        previous = Some(scan_segment(
            &mut file,
            len,
            session,
            p,
            &a,
            &mut state,
            previous.as_ref(),
        )?);
    }
    let last = previous.unwrap();
    Ok(Replay {
        state,
        tail: last.tail,
        tail_session: last.session,
        prefix_bytes: last.prefix,
    })
}
fn root_usage(root: &Path) -> Result<u64> {
    let mut total = 0;
    let mut count = 0;
    for entry in std::fs::read_dir(root).map_err(err)? {
        let entry = entry.map_err(err)?;
        let meta = entry.metadata().map_err(err)?;
        ensure(
            meta.is_file() && !entry.file_type().map_err(err)?.is_symlink(),
            "unexpected root entry",
        )?;
        total = add(total, meta.len())?;
        count += 1;
        ensure(count <= 96, "root entry cap")?;
    }
    Ok(total)
}
fn retain_authority(root: &Path, a: &Authority) -> Result<()> {
    let path = root.join(format!("authority-{}.bin", a.session));
    let bytes = a.encode();
    if path.exists() {
        ensure(read_bounded(&path, MIB)? == bytes, "authority conflict")
    } else {
        reserve_disk(root, a.disk, bytes.len() as u64 + 8192)?;
        persist_new(&path, &bytes)
    }
}
fn reserve_disk(root: &Path, limit: u64, additional: u64) -> Result<()> {
    ensure(
        add(root_usage(root)?, additional)? <= limit,
        "persistent disk reservation",
    )
}
fn configure_journal(
    j: &mut Journal<File>,
    root: &Path,
    a: &Authority,
    publication: bool,
) -> Result<()> {
    let spare = 8192 + 16 * 48 + if publication { 564_504 } else { 0 };
    let remaining = a
        .disk
        .checked_sub(root_usage(root)?)
        .and_then(|n| n.checked_sub(spare))
        .ok_or("journal/closure disk reservation")?;
    let mut journal_bytes = 0;
    for entry in std::fs::read_dir(root).map_err(err)? {
        let entry = entry.map_err(err)?;
        if entry.file_name().to_string_lossy().starts_with("journal-") {
            journal_bytes = add(journal_bytes, entry.metadata().map_err(err)?.len())?;
        }
    }
    let journal_remaining = (64 * MIB)
        .checked_sub(journal_bytes)
        .ok_or("journal aggregate cap")?;
    j.limit = add(j.bytes, remaining.min(journal_remaining))?;
    j.admission_limit = j
        .limit
        .checked_sub((a.workers as u64 + 8) * 512)
        .ok_or("terminal frame reservation")?;
    Ok(())
}
fn phase_remaining(start: Instant, a: &Authority) -> Result<Duration> {
    let used = ns(start.elapsed());
    ensure(used < a.wall, "invocation stage deadline")?;
    Ok(Duration::from_nanos(a.wall - used).min(Duration::from_secs(120)))
}
fn finish(
    root: &Path,
    p: &Plan,
    a: &Authority,
    j: &mut Journal<File>,
    s: &mut Projection,
    start: Instant,
    disposition: u8,
) -> Result<String> {
    finish_observed(
        p,
        a,
        j,
        s,
        &|| ns(start.elapsed()),
        &mut |bytes| {
            reserve_disk(root, a.disk, bytes.len() as u64 + 512)?;
            persist_new(&root.join(format!("summary-{}.txt", a.session)), bytes)
        },
        disposition,
    )
}
#[allow(clippy::too_many_arguments)]
fn finish_observed<S: Store>(
    p: &Plan,
    a: &Authority,
    j: &mut Journal<S>,
    s: &mut Projection,
    now: &dyn Fn() -> u64,
    retain: &mut dyn FnMut(&[u8]) -> Result<()>,
    disposition: u8,
) -> Result<String> {
    let snapshot = now();
    let snapshot_overrun = snapshot >= a.wall;
    let disposition = if snapshot_overrun { 2 } else { disposition };
    let report = format!(
        "plan={} session={} disposition={} {} observed_invocation_ns={} operational_wall_overrun={} wall_limit_ns={} mathematical_scope_complete={} io_stage_order=write,flush,sync,readback io_ns={:?} io_calls={:?}; timing snapshot precedes summary/terminal fences; cooperative controls only",
        hex(&p.id()),
        a.session,
        disposition,
        summary(s),
        snapshot,
        snapshot_overrun,
        a.wall,
        a.scope.iter().all(|&i| s.committed[i].is_some()),
        j.io_ns,
        j.io_calls
    );
    if j.frozen {
        return Err(format!(
            "writer frozen; summary not durably retained; {report}"
        ));
    }
    let retained = retain(report.as_bytes());
    let terminal_observed = now();
    let mut w = Encoder::default();
    w.u8(if retained.is_ok() && terminal_observed < a.wall {
        disposition
    } else {
        2
    });
    w.u64(terminal_observed);
    s.counters.encode(&mut w);
    record(j, s, Event::new(11, a.session, p.id(), w.0), p, a)
        .map_err(|e| format!("{e}; {report}"))?;
    retained.map_err(|e| format!("summary persistence failed: {e}; {report}"))?;
    let final_observed = now();
    let final_report = format!(
        "{report}; terminal_observed_invocation_ns={terminal_observed}; final_observed_invocation_ns={} final_operational_wall_overrun={} final_io_ns={:?}; final observation is not part of the preceding durable fence",
        final_observed,
        final_observed >= a.wall,
        j.io_ns
    );
    if snapshot_overrun || terminal_observed >= a.wall || final_observed >= a.wall {
        Err(format!("operational wall overrun; {final_report}"))
    } else {
        Ok(final_report)
    }
}
fn record<S: Store>(
    journal: &mut Journal<S>,
    state: &mut Projection,
    mut e: Event,
    p: &Plan,
    a: &Authority,
) -> Result<()> {
    e.sequence = journal.sequence.checked_add(1).ok_or("sequence overflow")?;
    e.previous = journal.previous;
    if (3..=5).contains(&e.kind) {
        // Constant-sized undo record; never clone the growing attempt inventory
        // per task. The coordinator cannot expose this private transition before
        // its fence completes. Restore it on *any* validation/persistence failure.
        let old_attempt = state.attempts.get(&e.attempt).cloned();
        let ordinal = e.ordinal as usize;
        let old_commit = state.committed.get(ordinal).copied();
        let old_counters = state.counters.clone();
        let old_sequence = state.sequence;
        let old_previous = state.previous;
        let old_admitted = state.session_admitted;
        let old_active = state.active;
        let result = state
            .apply(&e, p, Some(a))
            .and_then(|()| journal.commit(e.clone()).map(|_| ()));
        if let Err(error) = result {
            match old_attempt {
                Some(old) => {
                    state.attempts.insert(e.attempt, old);
                }
                None => {
                    state.attempts.remove(&e.attempt);
                }
            }
            if let Some(old) = old_commit {
                state.committed[ordinal] = old;
            }
            state.counters = old_counters;
            state.sequence = old_sequence;
            state.previous = old_previous;
            state.session_admitted = old_admitted;
            state.active = old_active;
            return Err(format!(
                "{error}; uncommitted event kind={} attempt={} ordinal={} bounded_payload={:?}",
                e.kind, e.attempt, e.ordinal, e.payload
            ));
        }
        Ok(())
    } else {
        let mut candidate = state.clone();
        candidate.apply(&e, p, Some(a))?;
        journal.commit(e)?;
        *state = candidate;
        Ok(())
    }
}
fn new_segment(root: &Path, session: u64, state: &Projection) -> Result<Journal<File>> {
    let f = OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(root.join(format!("journal-{session}.bin")))
        .map_err(err)?;
    f.sync_all().map_err(err)?;
    Ok(Journal::new(f, state.sequence, state.previous))
}
fn recovery_payload(recovered: &Replay, a: &Authority) -> Vec<u8> {
    let mut w = Encoder::default();
    w.u64(recovered.tail_session);
    w.u64(recovered.prefix_bytes);
    w.raw(&recovered.state.previous);
    w.u64(recovered.tail.len() as u64);
    w.raw(&hash(b"the-study/p2.6/tail/v1\0", &[&recovered.tail]));
    let debit = u64::from(
        !recovered.tail.is_empty()
            && recovered.tail_session == recovered.state.session
            && recovered.state.session_admitted < recovered.state.session_cap,
    );
    w.u64(debit);
    w.u64(debit * N);
    w.raw(&a.id());
    w.0
}

#[derive(Clone, Debug)]
struct Task {
    ordinal: usize,
    attempt: u64,
    worker: usize,
    deadline: Instant,
    limit_kind: u8,
    limit_value: u64,
    limit_origin: u64,
}
fn annotate_deadline(f: &mut Failure, task: &Task, end: u64) {
    if f.limit == 1 {
        f.limit = task.limit_kind;
        f.value = task.limit_value;
        f.observed = end.saturating_sub(task.limit_origin);
    }
}
#[derive(Debug)]
struct Failure {
    category: u8,
    source: String,
    board: Option<[u8; 5]>,
    started: bool,
    progress: Option<u64>,
    limit: u8,
    value: u64,
    observed: u64,
    message: String,
}
impl Failure {
    fn new(category: u8, source: &str, message: String) -> Self {
        Self {
            category,
            source: source.into(),
            board: None,
            started: true,
            progress: None,
            limit: 0,
            value: 0,
            observed: 0,
            message,
        }
    }
}
#[derive(Debug)]
struct Report {
    task: Task,
    start: u64,
    end: u64,
    result: std::result::Result<[u32; 3], Failure>,
}
fn genuine(
    mapping: CanonicalMapping,
    flag: &AtomicBool,
    deadline: Instant,
) -> std::result::Result<[u32; 3], Failure> {
    let d = mapping.canonical().deal();
    match exact_equity(
        d.hand(Position::SmallBlindButton),
        d.hand(Position::BigBlind),
        &EquityControl::new(flag, deadline),
    ) {
        Ok(r) => {
            if r.total_boards() != N
                || r.wins() + r.losses() + r.ties() != N
                || r.hero_twice_numerator() != 2 * r.wins() + r.ties()
                || r.villain_twice_numerator() != 2 * r.losses() + r.ties()
            {
                return Err(Failure::new(
                    2,
                    "CounterInvariantViolation",
                    "complete result invariant".into(),
                ));
            }
            let counts = ExactOutcomeCounts::new(r.wins() as u32, r.ties() as u32)
                .map_err(|e| Failure::new(2, "ExactOutcomeCounts", e.to_string()))?;
            CanonicalOutcomeRecord::new(&mapping, counts)
                .map_err(|e| Failure::new(2, "CanonicalOutcomeRecord", e.to_string()))?;
            Ok([r.wins() as u32, r.losses() as u32, r.ties() as u32])
        }
        Err(e) => {
            let mut f = Failure::new(1, "EquityError", e.to_string());
            match e {
                EquityError::Cancelled { completed_boards } => {
                    f.category = 5;
                    f.source = "Cancelled".into();
                    f.progress = Some(completed_boards);
                }
                EquityError::DeadlineExceeded { completed_boards } => {
                    f.category = 4;
                    f.source = "DeadlineExceeded".into();
                    f.progress = Some(completed_boards);
                    f.limit = 1;
                }
                EquityError::EvaluatorFailure { source: _, board } => {
                    f.source = "EvaluatorFailure".into();
                    f.board = Some(board.map(|c| c.id()));
                }
                EquityError::BoardCountMismatch { .. } => f.source = "BoardCountMismatch".into(),
                EquityError::CounterInvariantViolation { .. } => {
                    f.source = "CounterInvariantViolation".into()
                }
                EquityError::OverlappingHoleCards { .. } => {
                    f.source = "OverlappingHoleCards".into()
                }
            }
            Err(f)
        }
    }
}
fn bounded_text(s: &str, max: usize) -> (&str, bool) {
    let mut n = s.len().min(max);
    while !s.is_char_boundary(n) {
        n -= 1;
    }
    (&s[..n], n < s.len())
}
fn terminal_event(p: &Plan, a: &Authority, r: &Report) -> Result<Event> {
    let mut w = Encoder::default();
    let kind = match &r.result {
        Ok([wins, losses, ties]) => {
            w.raw(&p.rows[r.task.ordinal].tuple);
            for v in [*wins, *losses, *ties, N as u32] {
                w.u32(v)
            }
            w.u64(r.start);
            w.u64(r.end);
            w.u64(r.end.checked_sub(r.start).unwrap_or(u64::MAX));
            w.u64(N);
            4
        }
        Err(f) => {
            w.u8(f.category);
            w.fixed(bounded_text(&f.source, 48).0, 48)?;
            w.u8(f.board.is_some() as u8);
            w.raw(&f.board.unwrap_or([0; 5]));
            w.u8(f.started as u8);
            w.u8(f.progress.is_some() as u8);
            w.u64(f.progress.unwrap_or(0));
            w.u64(r.start);
            w.u64(r.end);
            w.u64(if r.start == u64::MAX || r.end == u64::MAX {
                u64::MAX
            } else {
                r.end.checked_sub(r.start).unwrap_or(u64::MAX)
            });
            w.u8(f.limit);
            w.u64(f.value);
            w.u64(f.observed);
            let (s, trunc) = bounded_text(&f.message, 128);
            w.u8(trunc as u8);
            w.fixed(s, 128)?;
            5
        }
    };
    Ok(Event::new(kind, a.session, p.id(), w.0).task(
        r.task.attempt,
        r.task.ordinal,
        p.rows[r.task.ordinal].key,
    ))
}
struct StopGuard<'a> {
    flag: &'a AtomicBool,
    senders: Vec<mpsc::SyncSender<Task>>,
    receiver: Option<mpsc::Receiver<Report>>,
}
impl Drop for StopGuard<'_> {
    fn drop(&mut self) {
        self.flag.store(true, Ordering::Release);
        self.senders.clear();
        self.receiver.take();
    }
}

fn accept_report<S: Store>(
    p: &Plan,
    a: &Authority,
    j: &mut Journal<S>,
    s: &mut Projection,
    r: &Report,
    flag: &AtomicBool,
) -> Result<bool> {
    if r.result.is_err() {
        flag.store(true, Ordering::Release);
    }
    let result = terminal_event(p, a, r).and_then(|e| record(j, s, e, p, a));
    if let Err(error) = result {
        flag.store(true, Ordering::Release);
        if j.frozen {
            return Err(error);
        }
        let f = Failure::new(
            2,
            "CoordinatorValidation",
            bounded_text(&error, 128).0.into(),
        );
        let replacement = Report {
            task: r.task.clone(),
            start: r.start,
            end: r.end,
            result: Err(f),
        };
        record(j, s, terminal_event(p, a, &replacement)?, p, a)?;
        return Ok(true);
    }
    Ok(r.result.is_err())
}
fn unknown_report(s: &Projection, worker: usize) -> Option<Report> {
    let attempt = s.active[worker]?;
    let old = s.attempts.get(&attempt)?;
    let mut f = Failure::new(
        8,
        "Disconnected",
        "worker exited without report; start/progress unknown".into(),
    );
    f.started = false;
    Some(Report {
        task: Task {
            ordinal: old.ordinal,
            attempt,
            worker,
            deadline: Instant::now(),
            limit_kind: 0,
            limit_value: 0,
            limit_origin: 0,
        },
        start: u64::MAX,
        end: u64::MAX,
        result: Err(f),
    })
}
// A local credit ends only when its matching report is consumed. Durable credit
// ends only at the terminal fence; a frozen writer retains that reservation.
#[allow(clippy::too_many_arguments)]
fn handle_report<S: Store>(
    p: &Plan,
    a: &Authority,
    j: &mut Journal<S>,
    s: &mut Projection,
    r: &Report,
    outstanding: &mut [bool],
    flag: &AtomicBool,
    failure: &mut Option<String>,
    live: &mut Vec<String>,
) {
    let worker = r.task.worker;
    let expected = worker < outstanding.len()
        && outstanding[worker]
        && s.active[worker] == Some(r.task.attempt)
        && s.attempts.get(&r.task.attempt).is_some_and(|t| {
            !t.terminal
                && t.ordinal == r.task.ordinal
                && t.worker as usize == worker
                && t.session == a.session
        });
    let result = if !expected {
        Err("unexpected worker/attempt/task identity".into())
    } else if j.frozen {
        Err("journal frozen; report not committed".into())
    } else {
        accept_report(p, a, j, s, r, flag)
    };
    match result {
        Ok(false) => {}
        Ok(true) => {
            flag.store(true, Ordering::Release);
            failure.get_or_insert("task/result failure".into());
        }
        Err(e) => {
            flag.store(true, Ordering::Release);
            failure.get_or_insert(e);
            // At most P bounded observations, including identity failures. The
            // durable ledger remains authoritative when extra reports appear.
            if live.len() < outstanding.len() {
                live.push(bounded_text(&format!("{r:?}"), 512).0.to_owned());
            }
        }
    }
    if expected {
        outstanding[worker] = false;
    }
}
#[allow(clippy::too_many_arguments)] // private coordinator with explicit invocation clock
fn coordinate<S: Store, F>(
    p: &Plan,
    a: &Authority,
    mappings: &[CanonicalMapping],
    journal: &mut Journal<S>,
    state: &mut Projection,
    executor: &F,
    cancel: &dyn Fn() -> Result<bool>,
    started: Instant,
    #[cfg(test)] probe: Option<&tests::revision::Probe>,
) -> Result<()>
where
    F: Fn(CanonicalMapping, &AtomicBool, Instant) -> std::result::Result<[u32; 3], Failure> + Sync,
{
    let deadline = started
        .checked_add(Duration::from_nanos(a.wall))
        .ok_or("session deadline overflow")?;
    ensure(
        p.required_data()? <= a.data && state.attempts.payload_bytes() as u64 <= a.data,
        "coordinator scoped data",
    )?;
    let flag = AtomicBool::new(false);
    let plan = p.id();
    std::thread::scope(|scope| -> Result<()> {
        let (tx, rx) = mpsc::sync_channel(a.workers as usize);
        let mut guard = StopGuard {
            flag: &flag,
            senders: Vec::new(),
            receiver: Some(rx),
        };
        let mut handles = Vec::new();
        for worker in 0..a.workers as usize {
            let (task_tx, task_rx) = mpsc::sync_channel::<Task>(1);
            let results = tx.clone();
            let flag = &flag;
            let handle = std::thread::Builder::new()
                .name(format!("payoff-{worker}"))
                .stack_size(2 << 20)
                .spawn_scoped(scope, move || {
                    while let Ok(task) = task_rx.recv() {
                        #[cfg(test)]
                        if probe.is_some_and(|p| p.before_task(&task)) {
                            break;
                        }
                        #[cfg(test)]
                        if tests::DISCONNECT.swap(false, Ordering::AcqRel) {
                            break;
                        }
                        let start = ns(started.elapsed());
                        let mut result = if flag.load(Ordering::Acquire) {
                            let mut f =
                                Failure::new(5, "CancelledBeforeStart", "not executed".into());
                            f.started = false;
                            f.progress = Some(0);
                            Err(f)
                        } else {
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                executor(mappings[task.ordinal], flag, task.deadline)
                            }))
                            .unwrap_or_else(|_| {
                                Err(Failure::new(
                                    7,
                                    "WorkerPanic",
                                    "worker unwound; progress unavailable".into(),
                                ))
                            })
                        };
                        let end = ns(started.elapsed());
                        if let Err(f) = &mut result {
                            annotate_deadline(f, &task, end);
                            flag.store(true, Ordering::Release);
                        }
                        #[cfg(test)]
                        let ordinal = task.ordinal;
                        let report = Report {
                            task,
                            start,
                            end,
                            result,
                        };
                        #[cfg(test)]
                        let report = if let Some(p) = probe {
                            p.mutate_report(report)
                        } else {
                            report
                        };
                        if results.send(report).is_err() {
                            break;
                        }
                        #[cfg(test)]
                        tests::after_report(ordinal);
                        #[cfg(test)]
                        if let Some(p) = probe {
                            p.after_report(ordinal, flag);
                        }
                    }
                })
                .map_err(err)?;
            guard.senders.push(task_tx);
            handles.push(handle);
        }
        drop(tx);
        let mut next = 0;
        let mut outstanding = vec![false; a.workers as usize];
        let mut failure: Option<String> = None;
        let mut live = Vec::with_capacity(a.workers as usize);
        loop {
            let stop = match cancel() {
                Ok(stop) => stop,
                Err(e) => {
                    failure.get_or_insert(e);
                    true
                }
            };
            if stop || Instant::now() >= deadline {
                flag.store(true, Ordering::Release);
                failure.get_or_insert("cancelled/session deadline".into());
            }
            if !flag.load(Ordering::Acquire) {
                for worker in 0..outstanding.len() {
                    if outstanding[worker] || next == a.scope.len() || flag.load(Ordering::Acquire)
                    {
                        continue;
                    }
                    let admitted = ns(started.elapsed());
                    if admitted >= a.wall {
                        flag.store(true, Ordering::Release);
                        failure.get_or_insert("session admission deadline".into());
                        break;
                    }
                    let ordinal = a.scope[next];
                    let attempt = state
                        .counters
                        .admitted()
                        .checked_add(1)
                        .ok_or("attempt overflow")?;
                    let origin = Instant::now();
                    let candidate_deadline = origin
                        .checked_add(Duration::from_nanos(a.task_wall))
                        .ok_or("task deadline")?;
                    let task_deadline = candidate_deadline.min(deadline);
                    let mut w = Encoder::default();
                    w.raw(&p.rows[ordinal].tuple);
                    w.u64(N);
                    w.u16(worker as u16);
                    w.u64(ns(task_deadline.duration_since(started)));
                    w.u64(admitted);
                    w.u64(a.wall - admitted);
                    if let Err(e) = record(
                        journal,
                        state,
                        Event::new(3, a.session, plan, w.0).task(
                            attempt,
                            ordinal,
                            p.rows[ordinal].key,
                        ),
                        p,
                        a,
                    ) {
                        flag.store(true, Ordering::Release);
                        failure.get_or_insert(e);
                        break;
                    }
                    next += 1;
                    outstanding[worker] = true;
                    let task = Task {
                        ordinal,
                        attempt,
                        worker,
                        deadline: task_deadline,
                        limit_kind: if candidate_deadline < deadline { 1 } else { 2 },
                        limit_value: if candidate_deadline < deadline {
                            a.task_wall
                        } else {
                            a.wall
                        },
                        limit_origin: if candidate_deadline < deadline {
                            ns(origin.duration_since(started))
                        } else {
                            0
                        },
                    };
                    match cancel() {
                        Ok(true) => flag.store(true, Ordering::Release),
                        Err(e) => {
                            failure.get_or_insert(e);
                            flag.store(true, Ordering::Release);
                        }
                        _ => {}
                    }
                    let stopped = flag.load(Ordering::Acquire) || Instant::now() >= deadline;
                    let dispatch = if stopped {
                        Err("stopped after admission fence")
                    } else {
                        guard.senders[worker]
                            .send(task.clone())
                            .map_err(|_| "dispatch failure")
                    };
                    if let Err(reason) = dispatch {
                        flag.store(true, Ordering::Release);
                        failure.get_or_insert(reason.into());
                        let mut f = Failure::new(
                            if stopped { 5 } else { 6 },
                            "NotDispatched",
                            reason.into(),
                        );
                        f.started = false;
                        f.progress = Some(0);
                        let t = ns(started.elapsed());
                        let r = Report {
                            task,
                            start: t,
                            end: t,
                            result: Err(f),
                        };
                        handle_report(
                            p,
                            a,
                            journal,
                            state,
                            &r,
                            &mut outstanding,
                            &flag,
                            &mut failure,
                            &mut live,
                        );
                        break;
                    }
                }
            }
            if flag.load(Ordering::Acquire) {
                guard.senders.clear();
                failure.get_or_insert("stop signaled".into());
            }
            if outstanding.iter().all(|b| !*b) {
                break;
            }
            #[cfg(test)]
            let forced_timeout = probe
                .is_some_and(|p| p.force_timeout(|| handles[0].is_finished(), &outstanding, state));
            #[cfg(not(test))]
            let forced_timeout = false;
            let received = if forced_timeout {
                Err(mpsc::RecvTimeoutError::Timeout)
            } else {
                guard
                    .receiver
                    .as_ref()
                    .unwrap()
                    .recv_timeout(Duration::from_millis(100))
            };
            match received {
                Ok(r) => {
                    handle_report(
                        p,
                        a,
                        journal,
                        state,
                        &r,
                        &mut outstanding,
                        &flag,
                        &mut failure,
                        &mut live,
                    );
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    // Do not classify a finished worker until queued reports have
                    // been drained. Only a subsequent empty queue permits Unknown.
                    if handles
                        .iter()
                        .enumerate()
                        .any(|(i, h)| outstanding[i] && h.is_finished())
                    {
                        #[cfg(test)]
                        if let Some(p) = probe {
                            p.before_fallback();
                        }
                        match guard.receiver.as_ref().unwrap().try_recv() {
                            Ok(r) => {
                                handle_report(
                                    p,
                                    a,
                                    journal,
                                    state,
                                    &r,
                                    &mut outstanding,
                                    &flag,
                                    &mut failure,
                                    &mut live,
                                );
                            }
                            Err(_) => {
                                flag.store(true, Ordering::Release);
                                failure.get_or_insert("worker ended without report".into());
                                for worker in 0..outstanding.len() {
                                    if outstanding[worker]
                                        && handles[worker].is_finished()
                                        && let Some(r) = unknown_report(state, worker)
                                    {
                                        handle_report(
                                            p,
                                            a,
                                            journal,
                                            state,
                                            &r,
                                            &mut outstanding,
                                            &flag,
                                            &mut failure,
                                            &mut live,
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    flag.store(true, Ordering::Release);
                    failure.get_or_insert("result channel disconnected".into());
                    for worker in 0..outstanding.len() {
                        if outstanding[worker]
                            && let Some(r) = unknown_report(state, worker)
                        {
                            handle_report(
                                p,
                                a,
                                journal,
                                state,
                                &r,
                                &mut outstanding,
                                &flag,
                                &mut failure,
                                &mut live,
                            );
                        }
                    }
                }
            }
        }
        drop(guard);
        for h in handles {
            h.join().map_err(|_| "worker join panic")?;
        }
        if journal.frozen {
            return Err(format!(
                "{}; bounded live reports={live:?}",
                failure.unwrap_or_else(|| "writer failed".into())
            ));
        }
        let elapsed = ns(started.elapsed());
        #[cfg(test)]
        let elapsed = probe.map_or(elapsed, |p| p.closure_elapsed(elapsed, a.wall));
        if elapsed >= a.wall {
            failure.get_or_insert(format!(
                "operational wall overrun before session closure: observed={elapsed} limit={}",
                a.wall
            ));
        }
        let mut counters = state.counters.clone();
        counters.closed_wall = add(counters.closed_wall, elapsed)?;
        let failed = failure.is_some() || next != a.scope.len();
        let mut w = Encoder::default();
        if failed {
            w.u8(1);
        }
        w.u64(elapsed);
        if failed {
            w.u8(if elapsed >= a.wall { 2 } else { 0 });
            w.u64(a.wall);
            w.u64(elapsed);
        }
        counters.encode(&mut w);
        record(
            journal,
            state,
            Event::new(if failed { 6 } else { 7 }, a.session, plan, w.0),
            p,
            a,
        )?;
        if let Some(e) = failure {
            Err(if live.is_empty() {
                e
            } else {
                format!("{e}; bounded live reports={live:?}")
            })
        } else {
            ensure(!failed, "incomplete session")
        }
    })
}
#[derive(Debug, PartialEq, Eq)]
struct Invocation {
    command: String,
    options: BTreeMap<String, String>,
}
fn parse(args: &[String]) -> Result<Invocation> {
    if args.is_empty() || args == ["--help"] {
        return Ok(Invocation {
            command: "help".into(),
            options: BTreeMap::new(),
        });
    }
    let command = args[0].as_str();
    let required: &[&str] = match command {
        "plan" => &["--input"],
        "prepare" => &["--proposal", "--root", "--authority"],
        "status" => &["--root"],
        "recover" | "start" | "resume" | "assemble" => &["--root", "--authority"],
        "cancel" => &["--root", "--session"],
        _ => return Err("unknown operation".into()),
    };
    ensure(
        (args.len() - 1).is_multiple_of(2),
        "option/value pairs required",
    )?;
    let mut options = BTreeMap::new();
    for pair in args[1..].as_chunks::<2>().0 {
        ensure(
            required.contains(&pair[0].as_str())
                && options.insert(pair[0].clone(), pair[1].clone()).is_none(),
            "unknown/duplicate option",
        )?;
    }
    ensure(options.len() == required.len(), "missing options")?;
    Ok(Invocation {
        command: command.into(),
        options,
    })
}
fn cancel_requested(root: &Path, p: &Plan, session: u64) -> Result<bool> {
    let path = root.join(format!("cancel-{session}.bin"));
    if !path.exists() {
        return Ok(false);
    }
    let b = read_bounded(&path, 48)?;
    ensure(b.len() == 48, "cancel size")?;
    let mut r = Decoder::new(&b);
    ensure(
        r.take(8)? == b"TSP26CN\0" && r.array::<32>()? == p.id() && r.u64()? == session,
        "cancel identity",
    )?;
    Ok(true)
}
fn summary(s: &Projection) -> String {
    let outstanding = s.outstanding_attempts();
    let progress_unavailable =
        outstanding > 0 || s.counters.observation_unavailable || s.counters.unknown() > 0;
    format!(
        "admitted={} started={} start_unavailable={} reserved_boards={} known_evaluated={} observed_complete={} observed_validated={} canonical_count={} failed={} cancelled={} unknown={} remaining={} closed_wall_ns={} reserved_wall_ns={} source_published={} observation_unavailable={} outstanding_attempts={} execution_progress_unavailable={} session={} session_state={}; unknown counts recorded classifications, not unresolved execution progress",
        s.counters.admitted(),
        s.counters.values[1],
        s.counters.values[2],
        s.counters.reserved_boards(),
        s.counters.values[4],
        s.counters.values[5],
        s.counters.values[6],
        s.counters.committed(),
        s.counters.values[8],
        s.counters.values[9],
        s.counters.unknown(),
        s.counters.values[11],
        s.counters.closed_wall,
        s.counters.reserved_wall,
        s.counters.published,
        s.counters.observation_unavailable,
        outstanding,
        progress_unavailable,
        s.session,
        if s.session == 0 {
            "not_opened"
        } else if s.session_closed {
            "closed_or_recovered"
        } else {
            "open_or_interrupted"
        }
    )
}
pub fn run(args: Vec<String>) -> Result<String> {
    let started = Instant::now();
    let call = parse(&args)?;
    if call.command == "help" {
        return Ok(HELP.into());
    }
    if call.command == "plan" {
        let p = Plan::decode(&read_bounded(Path::new(&call.options["--input"]), MIB)?)?;
        return Ok(format!(
            "plan={} inventory={} scope={} (inspection only)",
            hex(&p.id()),
            hex(&p.inventory_id()),
            p.scope.len()
        ));
    }
    let root = PathBuf::from(&call.options["--root"]);
    if call.command == "prepare" {
        ensure(!root.try_exists().map_err(err)?, "root already exists")?;
        let p = Plan::decode(&read_bounded(Path::new(&call.options["--proposal"]), MIB)?)?;
        ensure(p.kind != 1 && p.root == root, "prepare root/kind")?;
        let a = Authority::decode(&read_bounded(Path::new(&call.options["--authority"]), MIB)?)?;
        let mut state = Projection::new(&p);
        a.validate(&p, &state)?;
        let inventory = initialize(&p, a.data, phase_remaining(started, &a)?)?;
        drop(inventory);
        let bytes = p.encode();
        ensure(
            bytes.len() as u64 + a.encode().len() as u64 + 16384 <= a.disk,
            "prepare disk reservation",
        )?;
        phase_remaining(started, &a)?;
        std::fs::create_dir(&root).map_err(err)?;
        persist_new(&root.join("lock"), &[])?;
        let _lock = RootLock::acquire(&root, false)?;
        phase_remaining(started, &a)?;
        persist_new(&root.join("plan.bin"), &bytes)?;
        phase_remaining(started, &a)?;
        retain_authority(&root, &a)?;
        phase_remaining(started, &a)?;
        let mut j = new_segment(&root, a.session, &state)?;
        configure_journal(&mut j, &root, &a, false)?;
        let mut w = Encoder::default();
        w.raw(&p.inventory_id());
        w.u8(p.kind);
        record(
            &mut j,
            &mut state,
            Event::new(1, a.session, p.id(), w.0),
            &p,
            &a,
        )?;
        phase_remaining(started, &a)?;
        return Ok(format!("prepared plan={} no equity launched", hex(&p.id())));
    }
    let _lock = if call.command == "cancel" {
        None
    } else {
        Some(RootLock::acquire(&root, call.command == "status")?)
    };
    let p = Plan::decode(&read_bounded(&root.join("plan.bin"), MIB)?)?;
    ensure(p.root == root, "root identity")?;
    if call.command == "cancel" {
        let session = call.options["--session"].parse::<u64>().map_err(err)?;
        ensure(session > 0 && session <= 16, "session bound")?;
        let mut w = Encoder::default();
        w.raw(b"TSP26CN\0");
        w.raw(&p.id());
        w.u64(session);
        reserve_disk(&root, p.limits.disk, 48)?;
        persist_new(&root.join(format!("cancel-{session}.bin")), &w.0)?;
        return Ok("cancellation requested; not yet acknowledged".into());
    }
    ensure(root_usage(&root)? <= p.limits.disk, "root disk limit")?;
    let recovered = replay(&root, &p)?;
    if call.command == "status" {
        return Ok(format!(
            "{} tail_bytes={} (consistency only; no sealed certification)",
            summary(&recovered.state),
            recovered.tail.len()
        ));
    }
    let a = Authority::decode(&read_bounded(Path::new(&call.options["--authority"]), MIB)?)?;
    let mut state = recovered.state.clone();
    a.validate(&p, &state)?;
    if call.command == "assemble" {
        ensure(
            a.scope.is_empty() && a.attempts == 0,
            "assembly authority reserves zero equity",
        )?;
    }
    if matches!(call.command.as_str(), "start" | "resume") {
        ensure(!a.scope.is_empty() && p.kind != 1, "execution scope/kind")?;
        ensure(
            !cfg!(debug_assertions),
            "genuine execution requires release",
        )?;
    }
    if call.command != "start" {
        ensure(
            a.session > state.last_segment,
            "fresh continuation segment required",
        )?;
    }
    let inventory = initialize(&p, a.data, phase_remaining(started, &a)?)?;
    phase_remaining(started, &a)?;
    retain_authority(&root, &a)?;
    reserve_disk(
        &root,
        a.disk,
        (a.workers as u64 + 8) * 512
            + 8192
            + if p.kind == 3 && state.published.is_none() {
                564_504
            } else {
                0
            },
    )?;
    phase_remaining(started, &a)?;
    let mut j = if call.command == "start" {
        ensure(
            state.session == 0 && recovered.tail.is_empty() && recovered.tail_session == a.session,
            "start requires pristine prepared segment",
        )?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(root.join(format!("journal-{}.bin", a.session)))
            .map_err(err)?;
        let mut j = Journal::new(file, state.sequence, state.previous);
        j.bytes = recovered.prefix_bytes;
        j
    } else {
        let mut j = new_segment(&root, a.session, &state)?;
        configure_journal(&mut j, &root, &a, p.kind == 3 && state.published.is_none())?;
        for entry in std::fs::read_dir(&root).map_err(err)? {
            let entry = entry.map_err(err)?;
            if entry.file_name().to_string_lossy().starts_with("journal-") {
                phase_remaining(started, &a)?;
                OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(entry.path())
                    .map_err(err)?
                    .sync_all()
                    .map_err(err)?;
            }
        }
        record(
            &mut j,
            &mut state,
            Event::new(8, a.session, p.id(), recovery_payload(&recovered, &a)),
            &p,
            &a,
        )?;
        j
    };
    configure_journal(&mut j, &root, &a, p.kind == 3 && state.published.is_none())?;
    phase_remaining(started, &a)?;
    record(
        &mut j,
        &mut state,
        Event::new(2, a.session, p.id(), a.open_payload()),
        &p,
        &a,
    )?;
    if matches!(call.command.as_str(), "recover" | "assemble") {
        let elapsed = ns(started.elapsed());
        let mut counters = state.counters.clone();
        counters.closed_wall = add(counters.closed_wall, elapsed)?;
        let mut w = Encoder::default();
        w.u8(if elapsed >= a.wall { 2 } else { 5 });
        w.u64(elapsed);
        w.u8(if elapsed >= a.wall { 2 } else { 0 });
        w.u64(if elapsed >= a.wall { a.wall } else { 0 });
        w.u64(if elapsed >= a.wall { elapsed } else { 0 });
        counters.encode(&mut w);
        record(
            &mut j,
            &mut state,
            Event::new(6, a.session, p.id(), w.0),
            &p,
            &a,
        )?;
        if call.command == "recover" {
            return finish(&root, &p, &a, &mut j, &mut state, started, 3);
        }
    } else {
        let check = || -> Result<bool> {
            reserve_disk(&root, a.disk, (a.workers as u64 * 2 + 8) * 512 + 8192)?;
            cancel_requested(&root, &p, a.session)
        };
        if let Err(e) = coordinate(
            &p,
            &a,
            inventory.mappings(),
            &mut j,
            &mut state,
            &genuine,
            &check,
            started,
            #[cfg(test)]
            None,
        ) {
            let evidence = finish(&root, &p, &a, &mut j, &mut state, started, 2)
                .unwrap_or_else(|failure| failure);
            return Err(format!("{e}; {evidence}"));
        }
    }
    if state.counters.committed() != COUNT as u64 {
        return finish(&root, &p, &a, &mut j, &mut state, started, 3);
    }
    let publication = (|| -> Result<()> {
        ensure(p.kind == 3, "calibration cannot publish complete source")?;
        let records = assembly::ordered_records(&state.committed, inventory.mappings())?;
        let mut limits = SourceLimits::ordinary();
        limits.scoped_bytes = a.data as usize;
        limits.duration = phase_remaining(started, &a)?;
        let mut budget = SourceBudget::new(limits).map_err(err)?;
        let manifest = SourceManifest::new(
            GenerationMethod::DeclaredExhaustiveEnumeration,
            p.generator,
            p.evaluator,
        );
        if let Some((name, id, content, len)) = state.published.clone() {
            let bytes = read_bounded(&root.join(name), 564_504)?;
            ensure(bytes.len() as u64 == len, "published source length")?;
            let source = study_poker_engine::matchup_source::SourceCandidate::new(&bytes)
                .validate(
                    study_poker_engine::matchup_source::SourceIdentity::from_bytes(id),
                    &inventory,
                    &mut budget,
                )
                .map_err(err)?;
            ensure(
                source.content_digest().bytes() == content
                    && source.manifest() == &manifest
                    && source.records().len() == records.len()
                    && source.records().iter().zip(&records).all(|(a, b)| {
                        a.canonical() == b.canonical()
                            && a.counts().wins() == b.counts().wins()
                            && a.counts().ties() == b.counts().ties()
                    }),
                "retained publication association",
            )?;
            phase_remaining(started, &a)?;
            return Ok(());
        }
        let (bytes, id, content) =
            assembly::encode_validated(&manifest, &records, &inventory, &mut budget)?;
        phase_remaining(started, &a)?;
        reserve_disk(&root, a.disk, bytes.len() as u64 + 8192)?;
        let name = format!("source-{}-{}.candidate", hex(&id.bytes()), a.session);
        let mut w = Encoder::default();
        w.fixed(&name, 112)?;
        w.raw(&id.bytes());
        record(
            &mut j,
            &mut state,
            Event::new(9, a.session, p.id(), w.0),
            &p,
            &a,
        )?;
        phase_remaining(started, &a)?;
        assembly::retain_candidate(&root.join(&name), &bytes, id, &inventory, &mut budget)?;
        phase_remaining(started, &a)?;
        let mut w = Encoder::default();
        w.fixed(&name, 112)?;
        w.u64(bytes.len() as u64);
        w.raw(&content.bytes());
        w.raw(&id.bytes());
        record(
            &mut j,
            &mut state,
            Event::new(10, a.session, p.id(), w.0),
            &p,
            &a,
        )?;
        phase_remaining(started, &a)?;
        Ok(())
    })();
    let report = finish(
        &root,
        &p,
        &a,
        &mut j,
        &mut state,
        started,
        if publication.is_ok() { 1 } else { 2 },
    );
    match (publication, report) {
        (Ok(()), Ok(report)) => Ok(report),
        (Err(e), Ok(report)) => Err(format!("{e}; {report}")),
        (prior, Err(e)) => Err(format!("{e}; publication_result={prior:?}")),
    }
}

// Appended to a verbatim copy of the accepted native module. Not a production target.
fn author_main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    ensure(args.len() == 2, "author/readback requires artifact directory")?;
    let base = PathBuf::from(&args[1]);
    ensure(base.is_absolute(), "absolute evidence directory")?;
    if args[0] == "readback" {
        let root = base.join("calibration");
        let p = Plan::decode(&read_bounded(&root.join("plan.bin"), MIB)?)?;
        let a = Authority::decode(&read_bounded(&root.join("authority-1.bin"), MIB)?)?;
        let replayed = replay(&root, &p)?;
        println!("REPLAY {} tail_bytes={} plan={} authority={}", summary(&replayed.state), replayed.tail.len(), hex(&p.id()), hex(&a.id()));
        for &i in &p.scope {
            println!("COMMIT ordinal={i} row={:?} counts={:?}", p.rows[i], replayed.state.committed[i]);
        }
        let bytes = read_bounded(&root.join("journal-1.bin"), MIB)?;
        for frame in bytes.chunks_exact(512) {
            println!("EVENT {:?}", Event::decode(frame.try_into().unwrap())?);
        }
        return Ok(());
    }
    ensure(args[0] == "author", "closed helper mode")?;
    ensure(!base.join("proposal.bin").exists() && !base.join("calibration").exists(), "fresh preparation")?;
    let started = Instant::now();
    let mut structural = StructuralBudget::new(1_624_350, 4_512_768, Duration::from_secs(120), 64 << 20).map_err(err)?;
    let mut source = SourceBudget::new(SourceLimits::ordinary()).map_err(err)?;
    let catalog = CanonicalCatalog::build(&mut structural).map_err(err)?;
    let inventory = SourceInventory::prepare(&catalog, &mut structural, &mut source).map_err(err)?;
    let selected = [
        ("S1", [0,1,2,3], 101, 6, true),
        ("S2", [0,4,8,12], 4361, 8, false),
        ("S3", [0,1,4,5], 198, 12, false),
        ("S4", [0,1,2,6], 104, 24, false),
        ("S5", [0,1,2,4], 102, 48, false),
        ("S6", [0,4,1,5], 4032, 12, true),
    ];
    let rows: Vec<Row> = inventory.mappings().iter().map(Row::from_mapping).collect();
    ensure(rows.len() == COUNT, "complete sealed inventory")?;
    let mut scope = Vec::with_capacity(6);
    for (label, tuple, key, orbit, self_reversing) in selected {
        let ordinal = rows.binary_search_by_key(&tuple, |r| r.tuple).map_err(|_| "representative absent")?;
        let row = &rows[ordinal];
        ensure(row.key == key && row.orbit == orbit && row.self_reversing == self_reversing, "selected row association")?;
        println!("SELECT {label} ordinal={ordinal} row={row:?} orientation={:?}", inventory.mappings()[ordinal].orientation());
        scope.push(ordinal);
    }
    scope.sort_unstable();
    let p = Plan {
        kind: 2,
        generator: ImplementationClaim::new("study-native-generator", "1.0.0", "eccbf6f931c90ae0e01aa11f383034c9c660ce4a").map_err(err)?,
        evaluator: ImplementationClaim::new("study-direct-seven", "1.0.0", "1e4cb6aa9fc7c2ac43949dd1edd56bce3fc560b3").map_err(err)?,
        rows, scope,
        root: base.join("calibration"), initial_workers: 2, max_workers: 2,
        limits: Limits {attempts: 6, boards: 10_273_824, task_wall: 115_000_000_000, wall: 840_000_000_000, data: 64*MIB, stack: 4*MIB, disk: 16*MIB},
        extensions: false, approval: "owner-PE6.4-P2.6-C-2026-12-12".into(), identity: Default::default(), inventory_identity: Default::default(),
    };
    p.validate()?;
    let a = Authority {plan: p.id(), session: 1, previous: [0;32], scope: p.scope.clone(), workers: 2, attempts: 6, boards: 10_273_824, wall: p.limits.wall, task_wall: p.limits.task_wall, data: p.limits.data, stack: p.limits.stack, disk: p.limits.disk, retries: vec![], approval: p.approval.clone()};
    a.validate(&p, &Projection::new(&p))?;
    let bytes = p.encode();
    ensure(Plan::decode(&bytes)?.encode() == bytes, "plan codec round trip")?;
    let auth = a.encode();
    ensure(Authority::decode(&auth)?.encode() == auth, "authority codec round trip")?;
    ensure(started.elapsed() < Duration::from_secs(120), "author overall deadline")?;
    persist_new(&base.join("proposal.bin"), &bytes)?;
    persist_new(&base.join("authority.bin"), &auth)?;
    println!("PLAN id={} inventory={} authority={} required_data={} root={} scope={:?} limits={:?}", hex(&p.id()), hex(&p.inventory_id()), hex(&a.id()), p.required_data()?, p.root.display(), p.scope, p.limits);
    println!("AUTHOR elapsed_ns={} structural={:?} source={:?} catalog={:?} evaluator_calls=0", ns(started.elapsed()), structural.usage(), source.usage(), catalog.statistics());
    Ok(())
}
fn main() -> std::process::ExitCode {
    match author_main() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => { eprintln!("{e}"); std::process::ExitCode::FAILURE }
    }
}
