//! Shared by the developer binary and the existing complete synthetic fixture.
use std::{
    fs::OpenOptions,
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};
use study_poker_engine::{
    matchup_outcomes::{CanonicalOutcomeRecord, ExactOutcomeCounts},
    matchup_source::{
        ContentDigest, SourceBudget, SourceCandidate, SourceIdentity, SourceInventory,
        SourceManifest, encode_candidate_with_identity,
    },
    matchup_symmetry::CanonicalMapping,
};

/// Completion order never participates in encoding: rows are reconstructed in
/// the sealed inventory order from the coordinator's ordinal-indexed commits.
pub(crate) fn ordered_records(
    committed: &[Option<[u32; 3]>],
    mappings: &[CanonicalMapping],
) -> Result<Vec<CanonicalOutcomeRecord>, String> {
    if committed.len() != mappings.len() {
        return Err("committed inventory length".into());
    }
    committed
        .iter()
        .zip(mappings)
        .map(|(c, m)| {
            let [w, l, t] = c.ok_or("missing committed record")?;
            if u64::from(w) + u64::from(l) + u64::from(t) != 1_712_304 {
                return Err("committed conservation".into());
            }
            CanonicalOutcomeRecord::new(
                m,
                ExactOutcomeCounts::new(w, t).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())
        })
        .collect()
}
#[cfg(test)]
static FILE_OPERATIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(test)]
pub(crate) fn file_operations() -> u64 {
    FILE_OPERATIONS.load(std::sync::atomic::Ordering::Relaxed)
}
fn file_operation() {
    #[cfg(test)]
    FILE_OPERATIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

pub(crate) fn encode_validated(
    manifest: &SourceManifest,
    records: &[CanonicalOutcomeRecord],
    inventory: &SourceInventory,
    budget: &mut SourceBudget,
) -> Result<(Vec<u8>, SourceIdentity, ContentDigest), String> {
    let (bytes, identity) =
        encode_candidate_with_identity(manifest, records, budget).map_err(|e| e.to_string())?;
    let source = SourceCandidate::new(&bytes)
        .validate(identity, inventory, budget)
        .map_err(|e| e.to_string())?;
    Ok((bytes, identity, source.content_digest()))
}

/// Injectable file operations, used only by this private persistence boundary.
pub(crate) trait CandidateFile {
    fn write(&mut self, bytes: &[u8]) -> Result<(), String>;
    fn flush(&mut self) -> Result<(), String>;
    fn sync(&mut self) -> Result<(), String>;
    fn readback(&mut self, bytes: &mut [u8]) -> Result<(), String>;
}
impl CandidateFile for std::fs::File {
    fn write(&mut self, b: &[u8]) -> Result<(), String> {
        file_operation();
        self.write_all(b).map_err(|e| e.to_string())
    }
    fn flush(&mut self) -> Result<(), String> {
        file_operation();
        Write::flush(self).map_err(|e| e.to_string())
    }
    fn sync(&mut self) -> Result<(), String> {
        file_operation();
        self.sync_all().map_err(|e| e.to_string())
    }
    fn readback(&mut self, b: &mut [u8]) -> Result<(), String> {
        file_operation();
        self.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        self.read_exact(b).map_err(|e| e.to_string())?;
        if self.metadata().map_err(|e| e.to_string())?.len() != b.len() as u64 {
            return Err("candidate length mismatch".into());
        }
        Ok(())
    }
}
pub(crate) fn fence_candidate(
    file: &mut impl CandidateFile,
    bytes: &[u8],
) -> Result<Vec<u8>, String> {
    file.write(bytes)?;
    CandidateFile::flush(file)?;
    file.sync()?;
    let mut retained = vec![0; bytes.len()];
    file.readback(&mut retained)?;
    if retained != bytes {
        return Err("candidate readback mismatch".into());
    }
    Ok(retained)
}
pub(crate) fn retain_bytes(path: &Path, bytes: &[u8]) -> Result<Vec<u8>, String> {
    file_operation();
    let mut file = OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    fence_candidate(&mut file, bytes)
}
/// A retained candidate remains unpublished until its journal marker commits.
pub(crate) fn retain_candidate(
    path: &Path,
    bytes: &[u8],
    expected: SourceIdentity,
    inventory: &SourceInventory,
    budget: &mut SourceBudget,
) -> Result<(), String> {
    let retained = retain_bytes(path, bytes)?;
    SourceCandidate::new(&retained)
        .validate(expected, inventory, budget)
        .map_err(|e| e.to_string())?;
    Ok(())
}
