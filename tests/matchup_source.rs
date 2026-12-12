use study_poker_engine::matchup_source::{
    GenerationMethod, ImplementationClaim, SourceBudget, SourceLimits, SourceManifest,
    encode_candidate,
};
#[path = "../src/generation/assembly.rs"]
mod generator_assembly;

fn manifest() -> SourceManifest {
    let claim = ImplementationClaim::new(
        "fixture",
        "1.0.0",
        "0123456789abcdef0123456789abcdef01234567",
    )
    .unwrap();
    SourceManifest::new(GenerationMethod::SyntheticArithmetic, claim, claim)
}

#[test]
fn primitive_literal_header_and_manifest_have_no_native_layout() {
    let mut budget = SourceBudget::new(SourceLimits::ordinary()).unwrap();
    let bytes = encode_candidate(&manifest(), &[], &mut budget).unwrap();
    assert_eq!(&bytes[..8], b"TSP2SRC\0");
    assert_eq!(&bytes[8..14], &[1, 0, 0, 0, 0, 0]);
    // 80 fixed manifest bytes + two (length,fixture,length,1.0.0,40hex) claims.
    assert_eq!(&bytes[14..20], &[188, 0, 0, 0, 0, 0]);
    assert_eq!(bytes.len(), 240);
    assert_eq!(&bytes[20..28], &[1, 0, 1, 0, 0, 0, 0, 0]);
    assert_eq!(&bytes[84..92], &[176, 32, 26, 0, 160, 183, 0, 0]);
    assert_eq!(&bytes[92..100], &[1, 0, 1, 0, 0, 0, 0, 0]);
}

#[test]
fn primitive_claims_reject_noncanonical_text() {
    let sha = "0123456789abcdef0123456789abcdef01234567";
    for id in ["", " bad", "a/b", "☃"] {
        assert!(ImplementationClaim::new(id, "1.0.0", sha).is_err());
    }
    for version in ["", "1", "01.0.0", "1.0.0-extra", "4294967296.0.0"] {
        assert!(ImplementationClaim::new("fixture", version, sha).is_err());
    }
    assert!(ImplementationClaim::new("fixture", "1.0.0", &sha.to_uppercase()).is_err());
}

use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};
use study_poker_engine::{
    matchup_outcomes::{CanonicalOutcomeRecord, ExactOutcomeCounts},
    matchup_source::{SourceCandidate, SourceError, SourceIdentity, SourceInventory},
    matchup_symmetry::{CanonicalCatalog, StructuralBudget},
};

#[derive(Default)]
struct ReferenceWork {
    hashes: u64,
    bytes: u64,
}
impl ReferenceWork {
    fn hash(&mut self, pieces: &[&[u8]]) -> [u8; 32] {
        self.hashes += 1;
        let mut h = Sha256::new();
        for piece in pieces {
            self.bytes += piece.len() as u64;
            h.update(piece);
        }
        h.finalize().into()
    }
    // Independently composed from literal framing offsets; never uses production encoder/hash helpers.
    fn identity(&mut self, bytes: &[u8]) -> SourceIdentity {
        let m = u16::from_le_bytes([bytes[14], bytes[15]]) as usize;
        SourceIdentity::from_bytes(self.hash(&[
            b"the-study/p2.3/source\0",
            &bytes[..20],
            &bytes[20..20 + m],
            &bytes[20 + m..52 + m],
        ]))
    }
    fn rehash(&mut self, bytes: &mut [u8]) -> SourceIdentity {
        let m = u16::from_le_bytes([bytes[14], bytes[15]]) as usize;
        let h = self.hash(&[
            b"the-study/p2.3/records\0",
            &bytes[8..14],
            &bytes[20..92],
            &bytes[16..20],
            &bytes[52 + m..],
        ]);
        bytes[20 + m..52 + m].copy_from_slice(&h);
        self.identity(bytes)
    }
}
fn validate(
    bytes: &[u8],
    id: SourceIdentity,
    inventory: &SourceInventory,
    budget: &mut SourceBudget,
) -> Result<study_poker_engine::matchup_source::IntegrityValidatedSource, SourceError> {
    SourceCandidate::new(bytes).validate(id, inventory, budget)
}

// Sole complete P2.3 catalog/fixture execution: run only in final ordinary suite.
#[test]
fn complete_synthetic_source_integrity_coverage_corruption_and_ownership() {
    let started = Instant::now();
    let mut budget = SourceBudget::new(SourceLimits::ordinary()).unwrap();
    let mut structural =
        StructuralBudget::new(1_624_350, 4_516_864, Duration::from_secs(120), 64 << 20).unwrap();
    let catalog = CanonicalCatalog::build(&mut structural).unwrap();
    let inventory = SourceInventory::prepare(&catalog, &mut structural, &mut budget).unwrap();
    assert_eq!(inventory.mappings().len(), 47_008);
    let mut records: Vec<_> = inventory
        .mappings()
        .iter()
        .map(|m| {
            CanonicalOutcomeRecord::new(m, ExactOutcomeCounts::new(0, 1_712_304).unwrap()).unwrap()
        })
        .collect();
    let mut wire = encode_candidate(&manifest(), &records, &mut budget).unwrap();
    let start = 240;
    assert_eq!(wire.len(), 564_336);
    let mut reference = ReferenceWork::default();
    let id = reference.identity(&wire);
    let source = validate(&wire, id, &inventory, &mut budget).unwrap();
    assert_eq!(source.records().len(), 47_008);
    assert_eq!(source.identity(), id);
    assert_eq!(
        source.manifest().method(),
        GenerationMethod::SyntheticArithmetic
    );
    assert!(
        source
            .records()
            .iter()
            .all(|r| r.counts().ties() == 1_712_304)
    );
    let digest = source.content_digest();
    wire[start + 4] ^= 1;
    assert_eq!(source.records()[0].counts().wins(), 0);
    assert_eq!(source.identity(), id);
    wire[start + 4] ^= 1;
    let copied = wire.clone();
    let again = validate(&copied, id, &inventory, &mut budget).unwrap();
    drop(copied);
    assert_eq!(again.identity(), id);
    assert_eq!(
        encode_candidate(again.manifest(), again.records(), &mut budget).unwrap(),
        wire
    );
    drop(again);

    for index in [0, 23_504, 47_007] {
        let mut missing = wire.clone();
        missing.drain(start + 12 * index..start + 12 * (index + 1));
        missing[16..20].copy_from_slice(&47_007u32.to_le_bytes());
        let changed = reference.rehash(&mut missing);
        assert!(
            matches!(validate(&missing,changed,&inventory,&mut budget),Err(SourceError::Missing{ordinal}) if ordinal==index)
        );
        let mut duplicate = wire.clone();
        let from = if index == 0 { 1 } else { index - 1 };
        let record = wire[start + 12 * from..start + 12 * (from + 1)].to_vec();
        duplicate[start + 12 * index..start + 12 * (index + 1)].copy_from_slice(&record);
        let changed = reference.rehash(&mut duplicate);
        assert!(matches!(
            validate(&duplicate, changed, &inventory, &mut budget),
            Err(SourceError::Duplicate { .. })
        ));
    }
    let mut bad = wire.clone();
    let middle = 23_504;
    let first = wire[start + 12 * middle..start + 12 * (middle + 1)].to_vec();
    bad.copy_within(
        start + 12 * (middle + 1)..start + 12 * (middle + 2),
        start + 12 * middle,
    );
    bad[start + 12 * (middle + 1)..start + 12 * (middle + 2)].copy_from_slice(&first);
    let changed = reference.rehash(&mut bad);
    assert!(matches!(
        validate(&bad, changed, &inventory, &mut budget),
        Err(SourceError::Unsorted { .. })
    ));

    // Noncanonical but compatible tuple, invalid id, in-hand duplicate/order and overlap.
    for (tuple, kind) in [
        ([49, 50, 48, 51], 0),
        ([52, 1, 2, 3], 1),
        ([0, 0, 2, 3], 2),
        ([1, 0, 2, 3], 3),
        ([0, 1, 1, 2], 4),
    ] {
        let mut bad = wire.clone();
        bad[start..start + 4].copy_from_slice(&tuple);
        let changed = reference.rehash(&mut bad);
        let error = validate(&bad, changed, &inventory, &mut budget).unwrap_err();
        assert!(matches!(
            (kind, error),
            (0, SourceError::UnexpectedIdentity { .. })
                | (
                    1,
                    SourceError::InvalidRecord {
                        cause: study_poker_engine::matchup_source::RecordFailure::Card(_),
                        ..
                    }
                )
                | (
                    2,
                    SourceError::InvalidRecord {
                        cause: study_poker_engine::matchup_source::RecordFailure::Combo(_),
                        ..
                    }
                )
                | (
                    3,
                    SourceError::InvalidRecord {
                        cause:
                            study_poker_engine::matchup_source::RecordFailure::NoncanonicalCardOrder,
                        ..
                    }
                )
                | (
                    4,
                    SourceError::InvalidRecord {
                        cause: study_poker_engine::matchup_source::RecordFailure::Overlap(_),
                        ..
                    }
                )
        ));
    }
    for (wins, ties) in [(u32::MAX, 1u32), (1_712_304, 1), (1, 0)] {
        let index = if wins == 1 {
            inventory
                .mappings()
                .iter()
                .position(|m| m.is_self_reversing())
                .unwrap()
        } else {
            0
        };
        let mut bad = wire.clone();
        bad[start + 12 * index + 4..start + 12 * index + 8].copy_from_slice(&wins.to_le_bytes());
        bad[start + 12 * index + 8..start + 12 * index + 12].copy_from_slice(&ties.to_le_bytes());
        let changed = reference.rehash(&mut bad);
        assert!(matches!(
            validate(&bad, changed, &inventory, &mut budget),
            Err(SourceError::InvalidRecord {
                cause: study_poker_engine::matchup_source::RecordFailure::Outcome(_),
                ..
            })
        ));
    }
    for (offset, value) in [
        (0, 0),
        (8, 2),
        (10, 1),
        (12, 1),
        (20, 2),
        (22, 2),
        (24, 1),
        (26, 1),
        (84, 0),
        (88, 0),
        (92, 3),
        (96, 1),
        (100, 0),
        (109, b'X'),
        (114, b'G'),
    ] {
        let mut bad = wire.clone();
        bad[offset] = value;
        assert!(
            validate(&bad, id, &inventory, &mut budget).is_err(),
            "offset {offset}"
        );
    }
    for len in [
        0,
        7,
        13,
        19,
        20,
        100,
        207,
        208,
        239,
        240,
        wire.len() - 12,
        wire.len() - 1,
    ] {
        assert!(matches!(
            validate(&wire[..len], id, &inventory, &mut budget),
            Err(SourceError::Truncated)
        ));
    }
    let mut extra = wire.clone();
    extra.push(0);
    assert!(matches!(
        validate(&extra, id, &inventory, &mut budget),
        Err(SourceError::Trailing)
    ));
    let mut bad = wire.clone();
    bad[16..20].copy_from_slice(&47_007u32.to_le_bytes());
    assert!(matches!(
        validate(&bad, id, &inventory, &mut budget),
        Err(SourceError::Trailing)
    ));
    bad[16..20].copy_from_slice(&47_009u32.to_le_bytes());
    assert!(matches!(
        validate(&bad, id, &inventory, &mut budget),
        Err(SourceError::Metadata(_))
    ));
    let mut bad = wire.clone();
    bad[208] ^= 1;
    assert!(matches!(
        validate(&bad, id, &inventory, &mut budget),
        Err(SourceError::ContentMismatch)
    ));
    assert!(matches!(
        validate(
            &wire,
            SourceIdentity::from_bytes([0; 32]),
            &inventory,
            &mut budget
        ),
        Err(SourceError::IdentityMismatch)
    ));

    for name in ["record visits", "hashes", "scoped bytes", "input bytes"] {
        let mut limits = SourceLimits::ordinary();
        match name {
            "record visits" => limits.record_visits = 0,
            "hashes" => limits.hashes = 0,
            "scoped bytes" => limits.scoped_bytes = 0,
            _ => limits.input_bytes = 0,
        }
        let mut limited = SourceBudget::new(limits).unwrap();
        assert!(
            matches!(validate(&wire,id,&inventory,&mut limited),Err(SourceError::Resource(actual)) if actual==name)
        );
        println!(
            "SOURCE_FAILURE_WORK limit={name} usage={:?}",
            limited.usage()
        );
    }

    // A truthful arithmetic modification changes digest, without asserting poker truth.
    let b_index = inventory
        .mappings()
        .iter()
        .position(|m| m.canonical().key() == 1_672_075)
        .unwrap();
    records[b_index] = CanonicalOutcomeRecord::new(
        &inventory.mappings()[b_index],
        ExactOutcomeCounts::new(975_909, 5_854).unwrap(),
    )
    .unwrap();
    let changed_wire = encode_candidate(&manifest(), &records, &mut budget).unwrap();
    let changed_id = reference.identity(&changed_wire);
    assert_ne!(changed_id, id);
    assert!(matches!(
        validate(&changed_wire, id, &inventory, &mut budget),
        Err(SourceError::IdentityMismatch)
    ));
    let changed_source = validate(&changed_wire, changed_id, &inventory, &mut budget).unwrap();
    assert_ne!(changed_source.content_digest(), digest);
    assert_eq!(changed_source.records()[b_index].counts().losses(), 730_541);
    drop(changed_source);
    for (gen_id, eval_id, method) in [
        (
            "generator2",
            "fixture",
            GenerationMethod::SyntheticArithmetic,
        ),
        (
            "fixture",
            "evaluator2",
            GenerationMethod::SyntheticArithmetic,
        ),
        (
            "fixture",
            "fixture",
            GenerationMethod::DeclaredExhaustiveEnumeration,
        ),
    ] {
        let claim = |id| {
            ImplementationClaim::new(id, "1.0.0", "0123456789abcdef0123456789abcdef01234567")
                .unwrap()
        };
        let changed_manifest = SourceManifest::new(method, claim(gen_id), claim(eval_id));
        let candidate = encode_candidate(&changed_manifest, source.records(), &mut budget).unwrap();
        let changed_id = reference.identity(&candidate);
        assert_ne!(id, changed_id);
        let changed_source = validate(&candidate, changed_id, &inventory, &mut budget).unwrap();
        assert_eq!(changed_source.content_digest(), digest);
        // This is a caller claim, never a genuine classification.
        assert_eq!(changed_source.manifest().method(), method);
    }
    // P2.6 case64: reuse this sealed inventory and immutable complete synthetic
    // records. Separate budget; no catalog or genuine lineage is introduced.
    let mut assembly_limits = SourceLimits::ordinary();
    assembly_limits.encodings = 2;
    assembly_limits.attempts = 3;
    assembly_limits.record_visits = 94_016;
    assembly_limits.hashes = 12;
    assembly_limits.input_bytes = 4 << 20;
    assembly_limits.hash_bytes = 4 << 20;
    assembly_limits.output_bytes = 2 << 20;
    let mut assembly_budget = SourceBudget::new(assembly_limits).unwrap();
    let (candidate, candidate_id, _) = generator_assembly::encode_validated(
        &manifest(),
        source.records(),
        &inventory,
        &mut assembly_budget,
    )
    .unwrap();
    let mut assembly_reference = ReferenceWork::default();
    assert_eq!(assembly_reference.identity(&candidate), candidate_id);
    // Reuse this existing complete inventory, with no additional catalog. Fill
    // ordinal slots in reverse completion order and take the actual production
    // assembly handoff; final bytes must equal the independently validated source.
    let mut reverse_commits = vec![None; source.records().len()];
    for (ordinal, record) in source.records().iter().enumerate().rev() {
        reverse_commits[ordinal] = Some([
            record.counts().wins(),
            record.counts().losses(),
            record.counts().ties(),
        ]);
    }
    let assembled =
        generator_assembly::ordered_records(&reverse_commits, inventory.mappings()).unwrap();
    let reordered = encode_candidate(&manifest(), &assembled, &mut assembly_budget).unwrap();
    assert_eq!(
        reordered, candidate,
        "completion order changed complete source bytes"
    );
    let fixture_dir = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!(
            "p26-source-fixture-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
    std::fs::create_dir(&fixture_dir).unwrap();
    assert!(
        generator_assembly::retain_candidate(
            &fixture_dir
                .join("missing-parent")
                .join("synthetic.candidate"),
            &candidate,
            candidate_id,
            &inventory,
            &mut assembly_budget,
        )
        .is_err()
    );
    generator_assembly::retain_candidate(
        &fixture_dir.join("synthetic-unpublished.candidate"),
        &candidate,
        candidate_id,
        &inventory,
        &mut assembly_budget,
    )
    .unwrap();
    assert!(
        generator_assembly::retain_candidate(
            &fixture_dir.join("synthetic-unpublished.candidate"),
            &candidate,
            candidate_id,
            &inventory,
            &mut assembly_budget,
        )
        .is_err()
    );
    let retained = std::fs::read(fixture_dir.join("synthetic-unpublished.candidate")).unwrap();
    assert_eq!(retained, candidate);
    let assembly_usage = assembly_budget.usage();
    assert!(assembly_usage.hashes() + assembly_reference.hashes <= 12);
    assert!(assembly_usage.hash_bytes() + assembly_reference.bytes <= 4 << 20);
    assert_eq!(assembly_usage.record_visits(), 94_016);
    assert!(generator_assembly::file_operations() + 2 <= 32); // directory/read plus helper operations
    println!("GENERATOR_CASE64 synthetic unpublished readback PASS usage={assembly_usage:?}");
    drop(wire);
    assert_eq!(source.records()[b_index].counts().ties(), 1_712_304);
    let u = budget.usage();
    assert!(u.attempts() <= 96 && u.record_visits() <= 4_512_768);
    assert!(u.hashes() + reference.hashes <= 320);
    assert!(u.hash_bytes() + reference.bytes + 367 <= 128 << 20);
    assert_eq!(structural.usage().compatible_visits, 1_624_350);
    assert_eq!(structural.usage().transformations, 4_512_768);
    assert_eq!(structural.usage().address_checks, 1_758_276);
    assert!(started.elapsed() < Duration::from_secs(120));
    // Conservative simultaneous fixture/corruption capacities + production scoped peak.
    let fixture_scope = 12 * 564_504
        + 4 * 47_008 * size_of::<CanonicalOutcomeRecord>()
        + 2 * 47_008 * size_of::<study_poker_engine::matchup_symmetry::CanonicalMapping>()
        + structural.usage().peak_scoped_bytes;
    assert!(fixture_scope + u.peak_scoped_bytes() < 64 << 20);
    println!(
        "SOURCE_WORK structural={:?} source={u:?} reference_hashes={} reference_bytes={} fixture_scope={} elapsed_ms={}",
        structural.usage(),
        reference.hashes,
        reference.bytes,
        fixture_scope,
        started.elapsed().as_millis()
    );
}
