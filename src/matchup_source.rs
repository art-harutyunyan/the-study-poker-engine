//! Complete dataset integrity for supplied counts; never genuine-generation attestation.
use crate::{
    cards::{Card, CardError},
    chance::{ChanceError, PrivateDeal},
    combos::{Combo, ComboError},
    matchup_outcomes::{CanonicalOutcomeRecord, ExactOutcomeCounts, OutcomeError},
    matchup_symmetry::{CanonicalCatalog, CanonicalMapping, StructuralBudget, StructuralError},
};
use sha2::{Digest, Sha256};
use std::{
    fmt,
    time::{Duration, Instant},
};

pub const REPRESENTATIVES: usize = 47_008;
pub const MAX_SOURCE_BYTES: usize = 564_504;
const MAGIC: &[u8; 8] = b"TSP2SRC\0";
const VERSION: [u8; 6] = [1, 0, 0, 0, 0, 0];
const RECORD_DOMAIN: &[u8] = b"the-study/p2.3/records\0";
const SOURCE_DOMAIN: &[u8] = b"the-study/p2.3/source\0";

#[derive(Debug)]
pub enum SourceError {
    InvalidLimits,
    Resource(&'static str),
    Allocation(std::collections::TryReserveError),
    Metadata(&'static str),
    MissingMetadata(&'static str),
    Magic,
    FormatVersion,
    Incompatible(&'static str),
    LengthOverflow,
    Truncated,
    Trailing,
    Card(CardError),
    Combo(ComboError),
    Overlap(ChanceError),
    NoncanonicalCardOrder,
    UnexpectedIdentity {
        tuple: [u8; 4],
        reason: &'static str,
    },
    Duplicate {
        ordinal: usize,
    },
    Missing {
        ordinal: usize,
    },
    Unsorted {
        index: usize,
    },
    Outcome(OutcomeError),
    Structural(StructuralError),
    ContentMismatch,
    IdentityMismatch,
    InvalidRecord {
        index: usize,
        tuple: [u8; 4],
        cause: RecordFailure,
    },
}
#[derive(Debug)]
pub enum RecordFailure {
    Card(CardError),
    Combo(ComboError),
    Overlap(ChanceError),
    Outcome(OutcomeError),
    NoncanonicalCardOrder,
}
impl fmt::Display for RecordFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for RecordFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Card(e) => Some(e),
            Self::Combo(e) => Some(e),
            Self::Overlap(e) => Some(e),
            Self::Outcome(e) => Some(e),
            Self::NoncanonicalCardOrder => None,
        }
    }
}
impl SourceError {
    fn at_record(self, index: usize, tuple: [u8; 4]) -> Self {
        let cause = match self {
            Self::Card(e) => RecordFailure::Card(e),
            Self::Combo(e) => RecordFailure::Combo(e),
            Self::Overlap(e) => RecordFailure::Overlap(e),
            Self::Outcome(e) => RecordFailure::Outcome(e),
            Self::NoncanonicalCardOrder => RecordFailure::NoncanonicalCardOrder,
            other => return other,
        };
        Self::InvalidRecord {
            index,
            tuple,
            cause,
        }
    }
}
impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "source integrity: {self:?}")
    }
}
impl std::error::Error for SourceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidRecord { cause, .. } => Some(cause),
            Self::Allocation(e) => Some(e),
            Self::Card(e) => Some(e),
            Self::Combo(e) => Some(e),
            Self::Overlap(e) => Some(e),
            Self::Outcome(e) => Some(e),
            Self::Structural(e) => Some(e),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SourceLimits {
    pub attempts: u64,
    pub record_visits: u64,
    pub encodings: u64,
    pub hashes: u64,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub hash_bytes: u64,
    pub scoped_bytes: usize,
    pub duration: Duration,
}
impl SourceLimits {
    pub fn ordinary() -> Self {
        Self {
            attempts: 96,
            record_visits: 4_512_768,
            encodings: 32,
            hashes: 320,
            input_bytes: 128 << 20,
            output_bytes: 64 << 20,
            hash_bytes: 128 << 20,
            scoped_bytes: 64 << 20,
            duration: Duration::from_secs(120),
        }
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct SourceUsage {
    attempts: u64,
    record_visits: u64,
    encodings: u64,
    hashes: u64,
    input_bytes: u64,
    output_bytes: u64,
    hash_bytes: u64,
    peak_scoped_bytes: usize,
    allocation_requests: u64,
    allocation_bytes: u64,
}
impl SourceUsage {
    pub fn attempts(self) -> u64 {
        self.attempts
    }
    pub fn record_visits(self) -> u64 {
        self.record_visits
    }
    pub fn encodings(self) -> u64 {
        self.encodings
    }
    pub fn hashes(self) -> u64 {
        self.hashes
    }
    pub fn input_bytes(self) -> u64 {
        self.input_bytes
    }
    pub fn output_bytes(self) -> u64 {
        self.output_bytes
    }
    pub fn hash_bytes(self) -> u64 {
        self.hash_bytes
    }
    pub fn peak_scoped_bytes(self) -> usize {
        self.peak_scoped_bytes
    }
    pub fn allocation_requests(self) -> u64 {
        self.allocation_requests
    }
    pub fn allocation_bytes(self) -> u64 {
        self.allocation_bytes
    }
}
#[derive(Debug)]
pub struct SourceBudget {
    limits: SourceLimits,
    usage: SourceUsage,
    started: Instant,
}
fn charge(value: &mut u64, amount: u64, limit: u64, name: &'static str) -> Result<(), SourceError> {
    let next = value
        .checked_add(amount)
        .ok_or(SourceError::Resource(name))?;
    if next > limit {
        return Err(SourceError::Resource(name));
    }
    *value = next;
    Ok(())
}
impl SourceBudget {
    pub fn new(limits: SourceLimits) -> Result<Self, SourceError> {
        let max = SourceLimits::ordinary();
        if limits.attempts > max.attempts
            || limits.record_visits > max.record_visits
            || limits.encodings > max.encodings
            || limits.hashes > max.hashes
            || limits.input_bytes > max.input_bytes
            || limits.output_bytes > max.output_bytes
            || limits.hash_bytes > max.hash_bytes
            || limits.scoped_bytes > max.scoped_bytes
            || limits.duration > max.duration
        {
            return Err(SourceError::InvalidLimits);
        }
        Ok(Self {
            limits,
            usage: SourceUsage::default(),
            started: Instant::now(),
        })
    }
    pub fn usage(&self) -> SourceUsage {
        self.usage
    }
    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }
    fn check(&self) -> Result<(), SourceError> {
        if self.elapsed() >= self.limits.duration {
            return Err(SourceError::Resource("deadline"));
        }
        Ok(())
    }
    fn memory(&mut self, bytes: usize) -> Result<(), SourceError> {
        self.check()?;
        // Never release reservation credits: all previously returned allocations
        // may still be retained by a caller. This intentionally overestimates
        // live memory after drop/failure, without introducing shared ownership.
        let bytes = bytes
            .checked_add(
                usize::try_from(self.usage.allocation_bytes)
                    .map_err(|_| SourceError::Resource("scoped bytes"))?,
            )
            .ok_or(SourceError::Resource("scoped bytes"))?;
        if bytes > self.limits.scoped_bytes {
            return Err(SourceError::Resource("scoped bytes"));
        }
        self.usage.peak_scoped_bytes = self.usage.peak_scoped_bytes.max(bytes);
        Ok(())
    }
    fn reserve<T>(&mut self, count: usize) -> Result<Vec<T>, SourceError> {
        self.check()?;
        let bytes = count
            .checked_mul(size_of::<T>())
            .ok_or(SourceError::Resource("allocation size"))?;
        self.memory(bytes)?;
        self.usage.allocation_requests += 1;
        self.usage.allocation_bytes = self
            .usage
            .allocation_bytes
            .checked_add(bytes as u64)
            .ok_or(SourceError::Resource("allocation accounting"))?;
        let mut result = Vec::new();
        reserve_records(&mut result, count)?;
        // Capacity is observable and may exceed the requested minimum.
        let actual = result
            .capacity()
            .checked_mul(size_of::<T>())
            .ok_or(SourceError::Resource("capacity"))?;
        let extra = actual
            .checked_sub(bytes)
            .ok_or(SourceError::Resource("capacity"))?;
        self.usage.allocation_bytes = self
            .usage
            .allocation_bytes
            .checked_add(extra as u64)
            .ok_or(SourceError::Resource("allocation accounting"))?;
        self.memory(0)?;
        Ok(result)
    }
    fn hash(&mut self, pieces: &[&[u8]]) -> Result<[u8; 32], SourceError> {
        self.check()?;
        charge(&mut self.usage.hashes, 1, self.limits.hashes, "hashes")?;
        let mut hash = Sha256::new();
        for piece in pieces {
            charge(
                &mut self.usage.hash_bytes,
                piece.len() as u64,
                self.limits.hash_bytes,
                "hash bytes",
            )?;
            // Bound cancellation latency even for a complete record buffer.
            for chunk in piece.chunks(4096) {
                self.check()?;
                hash.update(chunk);
            }
        }
        Ok(hash.finalize().into())
    }
}

fn reserve_records<T>(vector: &mut Vec<T>, count: usize) -> Result<(), SourceError> {
    vector
        .try_reserve_exact(count)
        .map_err(SourceError::Allocation)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationMethod {
    SyntheticArithmetic,
    DeclaredExhaustiveEnumeration,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImplementationClaim {
    id: [u8; 64],
    id_len: u8,
    version: [u8; 32],
    version_len: u8,
    revision: [u8; 40],
}
impl ImplementationClaim {
    pub fn new(id: &str, version: &str, revision: &str) -> Result<Self, SourceError> {
        if id.is_empty() || version.is_empty() || revision.is_empty() {
            return Err(SourceError::MissingMetadata("implementation claim"));
        }
        if id.is_empty()
            || id.len() > 64
            || !id.as_bytes()[0].is_ascii_alphanumeric()
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(SourceError::Metadata("implementation identifier"));
        }
        if version.len() > 32
            || version.split('.').count() != 3
            || !version.split('.').all(|c| {
                !c.is_empty()
                    && c.bytes().all(|b| b.is_ascii_digit())
                    && (c.len() == 1 || !c.starts_with('0'))
                    && c.parse::<u32>().is_ok()
            })
        {
            return Err(SourceError::Metadata("implementation version"));
        }
        if revision.len() != 40
            || !revision
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(SourceError::Metadata("revision"));
        }
        let mut result = Self {
            id: [0; 64],
            id_len: id.len() as u8,
            version: [0; 32],
            version_len: version.len() as u8,
            revision: [0; 40],
        };
        result.id[..id.len()].copy_from_slice(id.as_bytes());
        result.version[..version.len()].copy_from_slice(version.as_bytes());
        result.revision.copy_from_slice(revision.as_bytes());
        Ok(result)
    }
    pub fn id(&self) -> &str {
        std::str::from_utf8(&self.id[..self.id_len as usize]).unwrap_or("")
    }
    pub fn version(&self) -> &str {
        std::str::from_utf8(&self.version[..self.version_len as usize]).unwrap_or("")
    }
    pub fn revision(&self) -> &[u8; 40] {
        &self.revision
    }
    fn encode(&self, bytes: &mut Vec<u8>) {
        bytes.push(self.id_len);
        bytes.extend_from_slice(&self.id[..self.id_len as usize]);
        bytes.push(self.version_len);
        bytes.extend_from_slice(&self.version[..self.version_len as usize]);
        bytes.extend_from_slice(&self.revision);
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceManifest {
    method: GenerationMethod,
    generator: ImplementationClaim,
    evaluator: ImplementationClaim,
}
impl SourceManifest {
    pub fn new(
        method: GenerationMethod,
        generator: ImplementationClaim,
        evaluator: ImplementationClaim,
    ) -> Self {
        Self {
            method,
            generator,
            evaluator,
        }
    }
    pub fn method(&self) -> GenerationMethod {
        self.method
    }
    pub fn generator(&self) -> &ImplementationClaim {
        &self.generator
    }
    pub fn evaluator(&self) -> &ImplementationClaim {
        &self.evaluator
    }
    fn encode(&self, budget: &mut SourceBudget) -> Result<Vec<u8>, SourceError> {
        let mut bytes = budget.reserve(356)?;
        for _ in 0..8 {
            bytes.extend_from_slice(&[1, 0, 1, 0, 0, 0, 0, 0]);
        }
        bytes.extend_from_slice(&1_712_304u32.to_le_bytes());
        bytes.extend_from_slice(&(REPRESENTATIVES as u32).to_le_bytes());
        bytes.extend_from_slice(
            &(match self.method {
                GenerationMethod::SyntheticArithmetic => 1u16,
                GenerationMethod::DeclaredExhaustiveEnumeration => 2,
            })
            .to_le_bytes(),
        );
        bytes.extend_from_slice(&VERSION);
        self.generator.encode(&mut bytes);
        self.evaluator.encode(&mut bytes);
        Ok(bytes)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentDigest([u8; 32]);
impl ContentDigest {
    pub fn bytes(self) -> [u8; 32] {
        self.0
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceIdentity([u8; 32]);
impl SourceIdentity {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
    pub fn bytes(self) -> [u8; 32] {
        self.0
    }
}
pub fn encode_candidate(
    manifest: &SourceManifest,
    records: &[CanonicalOutcomeRecord],
    budget: &mut SourceBudget,
) -> Result<Vec<u8>, SourceError> {
    budget.check()?;
    charge(
        &mut budget.usage.encodings,
        1,
        budget.limits.encodings,
        "encodings",
    )?;
    if records.len() > REPRESENTATIVES {
        return Err(SourceError::Metadata("record count"));
    }
    let manifest = manifest.encode(budget)?;
    let size = 52 + manifest.len() + 12 * records.len();
    budget.memory(size + size_of_val(records) + 4096)?;
    charge(
        &mut budget.usage.output_bytes,
        size as u64,
        budget.limits.output_bytes,
        "output bytes",
    )?;
    let mut bytes = budget.reserve(size)?;
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&VERSION);
    bytes.extend_from_slice(&(manifest.len() as u16).to_le_bytes());
    bytes.extend_from_slice(&(records.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&manifest);
    let digest_start = bytes.len();
    bytes.extend_from_slice(&[0; 32]);
    for record in records {
        budget.check()?;
        bytes.extend_from_slice(&record.canonical().tuple());
        bytes.extend_from_slice(&record.counts().wins().to_le_bytes());
        bytes.extend_from_slice(&record.counts().ties().to_le_bytes());
    }
    let digest = budget.hash(&[
        RECORD_DOMAIN,
        &VERSION,
        &manifest[..72],
        &(records.len() as u32).to_le_bytes(),
        &bytes[digest_start + 32..],
    ])?;
    bytes[digest_start..digest_start + 32].copy_from_slice(&digest);
    Ok(bytes)
}

/// Encode candidate bytes and derive their normative identity with the existing
/// framing/hash implementation. Neither completeness nor provenance is attested.
pub fn encode_candidate_with_identity(
    manifest: &SourceManifest,
    records: &[CanonicalOutcomeRecord],
    budget: &mut SourceBudget,
) -> Result<(Vec<u8>, SourceIdentity), SourceError> {
    let bytes = encode_candidate(manifest, records, budget)?;
    let framed = frame(&bytes, budget)?;
    let identity = source_identity(&bytes[..20], framed.manifest_bytes, framed.digest, budget)?;
    Ok((bytes, identity))
}

fn source_identity(
    header: &[u8],
    manifest: &[u8],
    content: [u8; 32],
    budget: &mut SourceBudget,
) -> Result<SourceIdentity, SourceError> {
    Ok(SourceIdentity(budget.hash(&[
        SOURCE_DOMAIN,
        header,
        manifest,
        &content,
    ])?))
}
fn validate_tuple(tuple: [u8; 4]) -> Result<PrivateDeal, SourceError> {
    let [a, b, c, d] = tuple.map(Card::try_from_id);
    let (a, b, c, d) = (
        a.map_err(SourceError::Card)?,
        b.map_err(SourceError::Card)?,
        c.map_err(SourceError::Card)?,
        d.map_err(SourceError::Card)?,
    );
    // Distinct-card constructor causes remain inspectable; reversed inputs are not normalized.
    let first = Combo::new(a, b).map_err(SourceError::Combo)?;
    let second = Combo::new(c, d).map_err(SourceError::Combo)?;
    if tuple[0] > tuple[1] || tuple[2] > tuple[3] {
        return Err(SourceError::NoncanonicalCardOrder);
    }
    PrivateDeal::new(first, second).map_err(SourceError::Overlap)
}
fn decode_record(
    bytes: &[u8],
    mapping: &CanonicalMapping,
) -> Result<CanonicalOutcomeRecord, SourceError> {
    let tuple = bytes
        .get(..4)
        .ok_or(SourceError::Truncated)?
        .try_into()
        .map_err(|_| SourceError::Truncated)?;
    validate_tuple(tuple)?;
    if tuple != mapping.canonical().tuple() {
        return Err(SourceError::UnexpectedIdentity {
            tuple,
            reason: "mapping mismatch",
        });
    }
    let wins = u32::from_le_bytes(
        bytes
            .get(4..8)
            .ok_or(SourceError::Truncated)?
            .try_into()
            .map_err(|_| SourceError::Truncated)?,
    );
    let ties = u32::from_le_bytes(
        bytes
            .get(8..12)
            .ok_or(SourceError::Truncated)?
            .try_into()
            .map_err(|_| SourceError::Truncated)?,
    );
    CanonicalOutcomeRecord::new(
        mapping,
        ExactOutcomeCounts::new(wins, ties).map_err(SourceError::Outcome)?,
    )
    .map_err(SourceError::Outcome)
}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], SourceError> {
        let end = self
            .offset
            .checked_add(count)
            .ok_or(SourceError::LengthOverflow)?;
        let bytes = self
            .bytes
            .get(self.offset..end)
            .ok_or(SourceError::Truncated)?;
        self.offset = end;
        Ok(bytes)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], SourceError> {
        self.take(N)?.try_into().map_err(|_| SourceError::Truncated)
    }
    fn u16(&mut self) -> Result<u16, SourceError> {
        Ok(u16::from_le_bytes(self.array()?))
    }
    fn u32(&mut self) -> Result<u32, SourceError> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    fn claim(&mut self) -> Result<ImplementationClaim, SourceError> {
        let id_len = self.array::<1>()?[0] as usize;
        if id_len == 0 {
            return Err(SourceError::MissingMetadata("implementation id"));
        }
        if id_len > 64 {
            return Err(SourceError::Metadata("implementation id length"));
        }
        let id = self.take(id_len)?;
        let version_len = self.array::<1>()?[0] as usize;
        if version_len == 0 {
            return Err(SourceError::MissingMetadata("implementation version"));
        }
        if version_len > 32 {
            return Err(SourceError::Metadata("implementation version length"));
        }
        let version = self.take(version_len)?;
        let revision = self.take(40)?;
        let ascii = |v| std::str::from_utf8(v).map_err(|_| SourceError::Metadata("claim text"));
        ImplementationClaim::new(ascii(id)?, ascii(version)?, ascii(revision)?)
    }
}
struct Frame<'a> {
    manifest: SourceManifest,
    manifest_bytes: &'a [u8],
    digest: [u8; 32],
    records: &'a [u8],
    count: usize,
}
fn frame<'a>(bytes: &'a [u8], budget: &mut SourceBudget) -> Result<Frame<'a>, SourceError> {
    budget.check()?;
    charge(
        &mut budget.usage.attempts,
        1,
        budget.limits.attempts,
        "attempts",
    )?;
    if bytes.len() > MAX_SOURCE_BYTES {
        return Err(SourceError::Resource("input size"));
    }
    charge(
        &mut budget.usage.input_bytes,
        bytes.len() as u64,
        budget.limits.input_bytes,
        "input bytes",
    )?;
    let mut r = Reader { bytes, offset: 0 };
    if r.take(8)? != MAGIC {
        return Err(SourceError::Magic);
    }
    if r.take(6)? != VERSION {
        return Err(SourceError::FormatVersion);
    }
    let manifest_len = r.u16()? as usize;
    if !(176..=356).contains(&manifest_len) {
        return Err(SourceError::Metadata("manifest length"));
    }
    let count = r.u32()? as usize;
    if count > REPRESENTATIVES {
        return Err(SourceError::Metadata("record count"));
    }
    let expected = 52usize
        .checked_add(manifest_len)
        .and_then(|s| count.checked_mul(12).and_then(|n| s.checked_add(n)))
        .ok_or(SourceError::LengthOverflow)?;
    if bytes.len() < expected {
        return Err(SourceError::Truncated);
    }
    if bytes.len() > expected {
        return Err(SourceError::Trailing);
    }
    let manifest_bytes = r.take(manifest_len)?;
    let mut m = Reader {
        bytes: manifest_bytes,
        offset: 0,
    };
    for name in [
        "rules",
        "deck",
        "card",
        "combo",
        "canonical",
        "orientation",
        "outcome",
        "coverage",
    ] {
        if m.take(8)? != [1, 0, 1, 0, 0, 0, 0, 0] {
            return Err(SourceError::Incompatible(name));
        }
    }
    if m.u32()? != 1_712_304 {
        return Err(SourceError::Incompatible("denominator"));
    }
    if m.u32()? as usize != REPRESENTATIVES {
        return Err(SourceError::Incompatible("inventory"));
    }
    let method = match m.u16()? {
        1 => GenerationMethod::SyntheticArithmetic,
        2 => GenerationMethod::DeclaredExhaustiveEnumeration,
        _ => return Err(SourceError::Incompatible("generation method")),
    };
    if m.take(6)? != VERSION {
        return Err(SourceError::Incompatible("generation method version"));
    }
    let generator = m.claim()?;
    let evaluator = m.claim()?;
    if m.offset != manifest_len {
        return Err(SourceError::Metadata("unknown manifest fields"));
    }
    let manifest = SourceManifest::new(method, generator, evaluator);
    let digest = r.array()?;
    let records = r.take(count * 12)?;
    Ok(Frame {
        manifest,
        manifest_bytes,
        digest,
        records,
        count,
    })
}

/// Reusable canonical inventory, built exclusively from the accepted sealed catalog.
#[derive(Debug)]
pub struct SourceInventory {
    mappings: Vec<CanonicalMapping>,
}
impl SourceInventory {
    pub fn prepare(
        catalog: &CanonicalCatalog,
        structural: &mut StructuralBudget,
        data: &mut SourceBudget,
    ) -> Result<Self, SourceError> {
        let representatives = catalog.representatives();
        if representatives.len() != REPRESENTATIVES
            || !representatives
                .windows(2)
                .all(|w| w[0].tuple() < w[1].tuple())
        {
            return Err(SourceError::Incompatible("sealed catalog inventory"));
        }
        data.memory(
            size_of_val(representatives) + REPRESENTATIVES * size_of::<CanonicalMapping>() + 4096,
        )?;
        let mut mappings = data.reserve::<CanonicalMapping>(REPRESENTATIVES)?;
        for representative in representatives {
            data.check()?;
            let mapping = CanonicalMapping::new(representative.deal(), structural)
                .map_err(SourceError::Structural)?;
            if mapping.canonical() != *representative {
                return Err(SourceError::Incompatible("catalog association"));
            }
            mappings.push(mapping);
        }
        data.memory(
            size_of_val(representatives)
                + mappings.capacity() * size_of::<CanonicalMapping>()
                + 4096,
        )?;
        Ok(Self { mappings })
    }
    pub fn mappings(&self) -> &[CanonicalMapping] {
        &self.mappings
    }
}

/// Borrowed, untrusted input. Construction does not establish integrity or provenance.
#[derive(Debug, Clone, Copy)]
pub struct SourceCandidate<'a> {
    bytes: &'a [u8],
}
/// Complete arithmetic and dataset-integrity checks passed; generation remains unattested.
#[derive(Debug)]
pub struct IntegrityValidatedSource {
    manifest: SourceManifest,
    records: Vec<CanonicalOutcomeRecord>,
    content: ContentDigest,
    identity: SourceIdentity,
}
impl IntegrityValidatedSource {
    pub fn manifest(&self) -> &SourceManifest {
        &self.manifest
    }
    pub fn records(&self) -> &[CanonicalOutcomeRecord] {
        &self.records
    }
    pub fn content_digest(&self) -> ContentDigest {
        self.content
    }
    pub fn identity(&self) -> SourceIdentity {
        self.identity
    }
}
impl<'a> SourceCandidate<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }
    pub fn validate(
        self,
        expected: SourceIdentity,
        inventory: &SourceInventory,
        budget: &mut SourceBudget,
    ) -> Result<IntegrityValidatedSource, SourceError> {
        let frame = frame(self.bytes, budget)?;
        const SEEN_BYTES: usize = REPRESENTATIVES.div_ceil(8);
        let overhead = self.bytes.len()
            + inventory.mappings.capacity() * size_of::<CanonicalMapping>()
            + SEEN_BYTES
            + 4096;
        budget.memory(overhead + frame.count * size_of::<CanonicalOutcomeRecord>())?;
        let mut records = budget.reserve::<CanonicalOutcomeRecord>(frame.count)?;
        budget.memory(overhead + records.capacity() * size_of::<CanonicalOutcomeRecord>())?;
        let mut seen = [0u8; SEEN_BYTES];
        let mut previous = None;
        for (index, wire) in frame.records.as_chunks::<12>().0.iter().enumerate() {
            budget.check()?;
            charge(
                &mut budget.usage.record_visits,
                1,
                budget.limits.record_visits,
                "record visits",
            )?;
            let tuple = wire[..4].try_into().map_err(|_| SourceError::Truncated)?;
            validate_tuple(tuple).map_err(|e| e.at_record(index, tuple))?;
            let ordinal = inventory
                .mappings
                .binary_search_by_key(&tuple, |m| m.canonical().tuple())
                .map_err(|_| SourceError::UnexpectedIdentity {
                    tuple,
                    reason: "noncanonical",
                })?;
            if seen[ordinal / 8] & (1 << (ordinal % 8)) != 0 {
                return Err(SourceError::Duplicate { ordinal });
            }
            if previous.is_some_and(|p| ordinal < p) {
                return Err(SourceError::Unsorted { index });
            }
            let record = decode_record(wire, &inventory.mappings[ordinal])
                .map_err(|e| e.at_record(index, tuple))?;
            seen[ordinal / 8] |= 1 << (ordinal % 8);
            previous = Some(ordinal);
            records.push(record);
        }
        if let Some(ordinal) = (0..REPRESENTATIVES).find(|&i| seen[i / 8] & (1 << (i % 8)) == 0) {
            return Err(SourceError::Missing { ordinal });
        }
        let content = budget.hash(&[
            RECORD_DOMAIN,
            &VERSION,
            &frame.manifest_bytes[..72],
            &(frame.count as u32).to_le_bytes(),
            frame.records,
        ])?;
        if content != frame.digest {
            return Err(SourceError::ContentMismatch);
        }
        let identity = source_identity(&self.bytes[..20], frame.manifest_bytes, content, budget)?;
        if identity != expected {
            return Err(SourceError::IdentityMismatch);
        }
        budget.check()?;
        Ok(IntegrityValidatedSource {
            manifest: frame.manifest,
            records,
            content: ContentDigest(content),
            identity,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        cards::Card,
        chance::PrivateDeal,
        combos::Combo,
        matchup_symmetry::{CanonicalMapping, StructuralBudget},
    };

    fn budget() -> SourceBudget {
        SourceBudget::new(SourceLimits::ordinary()).unwrap()
    }
    fn hex(bytes: [u8; 32]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    #[test]
    fn primitive_independent_sha_and_framed_identity_vectors() {
        let mut b = budget();
        assert_eq!(
            hex(b.hash(&[b""]).unwrap()),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(b.hash(&[b"abc"]).unwrap()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(b
                .hash(&[b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"])
                .unwrap()),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        let claim = ImplementationClaim::new(
            "fixture",
            "1.0.0",
            "0123456789abcdef0123456789abcdef01234567",
        )
        .unwrap();
        let bytes = encode_candidate(
            &SourceManifest::new(GenerationMethod::SyntheticArithmetic, claim, claim),
            &[],
            &mut b,
        )
        .unwrap();
        assert_eq!(
            hex(bytes[208..240].try_into().unwrap()),
            "589068ffc0e6d1e5264bb1df303beccf9afa4efdfc33099e2f34819baa972b56"
        );
        assert_eq!(
            hex(source_identity(
                &bytes[..20],
                &bytes[20..208],
                bytes[208..].try_into().unwrap(),
                &mut b
            )
            .unwrap()
            .bytes()),
            "038d7abf5babfc2e907eb42571ff7e34b8193cc71047c6e35d54c4b07297a4f6"
        );
    }

    #[test]
    fn record_helper_preserves_math_and_identity_failures() {
        let hand = |a, b| {
            Combo::new(Card::try_from_id(a).unwrap(), Card::try_from_id(b).unwrap()).unwrap()
        };
        let deal = PrivateDeal::new(hand(0, 1), hand(2, 3)).unwrap();
        let mut structural =
            StructuralBudget::new(0, 48, Duration::from_secs(120), 1 << 20).unwrap();
        let mapping = CanonicalMapping::new(deal, &mut structural).unwrap();
        let mut wire = [0u8; 12];
        wire[..4].copy_from_slice(&mapping.canonical().tuple());
        wire[8..].copy_from_slice(&1_712_304u32.to_le_bytes());
        assert_eq!(
            decode_record(&wire, &mapping).unwrap().counts().ties(),
            1_712_304
        );
        wire[4..8].copy_from_slice(&1u32.to_le_bytes());
        assert!(matches!(
            decode_record(&wire, &mapping),
            Err(SourceError::Outcome(_))
        ));
        wire[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(matches!(
            decode_record(&wire, &mapping),
            Err(SourceError::Outcome(_))
        ));
        wire[0] = 52;
        assert!(matches!(
            validate_tuple(wire[..4].try_into().unwrap()),
            Err(SourceError::Card(_))
        ));
        assert_eq!(structural.usage().transformations, 48);
        println!("SOURCE_HELPER_WORK transformations=48 compatible_visits=0");
    }

    #[test]
    fn framing_rejects_corruption_and_consumes_attempts_without_catalog() {
        let mut b = budget();
        let claim = ImplementationClaim::new(
            "fixture",
            "1.0.0",
            "0123456789abcdef0123456789abcdef01234567",
        )
        .unwrap();
        let bytes = encode_candidate(
            &SourceManifest::new(GenerationMethod::SyntheticArithmetic, claim, claim),
            &[],
            &mut b,
        )
        .unwrap();
        assert_eq!(frame(&bytes, &mut b).unwrap().count, 0);
        for (offset, value) in [(8, 2), (84, 0), (109, b'X')] {
            let mut bad = bytes.clone();
            bad[offset] = value;
            assert!(frame(&bad, &mut b).is_err(), "offset {offset}");
        }
        for len in [0, 19, 208, 239] {
            assert!(matches!(
                frame(&bytes[..len], &mut b),
                Err(SourceError::Truncated)
            ));
        }
        let mut extra = bytes.clone();
        extra.push(0);
        assert!(matches!(frame(&extra, &mut b), Err(SourceError::Trailing)));
        assert_eq!(b.usage().attempts(), 9);
        let mut limits = SourceLimits::ordinary();
        limits.attempts = 0;
        let mut exhausted = SourceBudget::new(limits).unwrap();
        assert!(matches!(
            frame(&bytes, &mut exhausted),
            Err(SourceError::Resource("attempts"))
        ));
        limits = SourceLimits::ordinary();
        limits.scoped_bytes = 0;
        assert!(matches!(
            encode_candidate(
                &SourceManifest::new(GenerationMethod::SyntheticArithmetic, claim, claim),
                &[],
                &mut SourceBudget::new(limits).unwrap()
            ),
            Err(SourceError::Resource("scoped bytes"))
        ));
    }

    #[test]
    fn resource_failures_preserve_usage_and_allocation_cause() {
        use std::error::Error;
        let mut v: Vec<u64> = Vec::new();
        let error = reserve_records(&mut v, usize::MAX).unwrap_err();
        assert!(matches!(error, SourceError::Allocation(_)));
        assert!(error.source().is_some());
        assert!(v.is_empty());
        let mut limits = SourceLimits::ordinary();
        limits.scoped_bytes = 8;
        let mut retained = SourceBudget::new(limits).unwrap();
        let first = retained.reserve::<u64>(1).unwrap();
        assert!(matches!(
            retained.reserve::<u64>(1),
            Err(SourceError::Resource("scoped bytes"))
        ));
        assert_eq!(first.len(), 0);
        let mut limits = SourceLimits::ordinary();
        limits.hashes = 1;
        let mut b = SourceBudget::new(limits).unwrap();
        b.hash(&[b"abc"]).unwrap();
        assert!(matches!(
            b.hash(&[b"abc"]),
            Err(SourceError::Resource("hashes"))
        ));
        assert_eq!((b.usage().hashes(), b.usage().hash_bytes()), (1, 3));
        limits = SourceLimits::ordinary();
        limits.hash_bytes = 2;
        let mut b = SourceBudget::new(limits).unwrap();
        assert!(matches!(
            b.hash(&[b"abc"]),
            Err(SourceError::Resource("hash bytes"))
        ));
        assert_eq!((b.usage().hashes(), b.usage().hash_bytes()), (1, 0));
        limits = SourceLimits::ordinary();
        limits.duration = Duration::ZERO;
        assert!(matches!(
            SourceBudget::new(limits).unwrap().hash(&[b""]),
            Err(SourceError::Resource("deadline"))
        ));
        limits = SourceLimits::ordinary();
        limits.hashes += 1;
        assert!(matches!(
            SourceBudget::new(limits),
            Err(SourceError::InvalidLimits)
        ));
    }
    #[test]
    fn record_context_retains_index_tuple_and_underlying_cause() {
        use std::error::Error;
        let tuple = [52, 1, 2, 3];
        let error = validate_tuple(tuple).unwrap_err().at_record(37, tuple);
        assert!(
            matches!(&error,SourceError::InvalidRecord{index:37,tuple:t,cause:RecordFailure::Card(_)} if *t==tuple)
        );
        assert!(error.source().unwrap().source().is_some());
    }
}
