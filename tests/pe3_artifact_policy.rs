//! Only inert T01.1 policy fixtures. This target imports no engine/supervisor code.
#[path = "support/pe3_artifact_policy.rs"]
mod policy;
use policy::*;

const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HASH: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const ROOT: &str = r"C:\inert\engine";
const EXE: &str = r"C:\inert\engine\target\release\deps\fixture.exe";

fn build() -> Build<'static> {
    Build {
        package: "study-poker-engine",
        package_id: "inert-package-id@0.1.0",
        target: "equity_supervised",
        triple: "x86_64-pc-windows-msvc",
        profile: "release",
        compiler_release: "1.100.1",
        compiler_commit: SHA,
        cargo: "inert-cargo-identity",
        linker: "inert-linker-identity",
        sdk: "inert-sdk-identity",
        configuration_sha256: HASH,
        lock_sha256: HASH,
        arguments: BUILD_ARGS,
    }
}
fn inputs() -> Vec<Input<'static>> {
    REQUIRED_INPUTS
        .iter()
        .map(|path| Input { path, sha256: HASH })
        .collect()
}
fn expected<'a>(inputs: &'a [Input<'a>]) -> Expected<'a> {
    Expected {
        source: SHA,
        root: ROOT,
        build: build(),
        inputs,
    }
}
fn manifest<'a>(inputs: &'a [Input<'a>]) -> Manifest<'a> {
    Manifest {
        schema: 1,
        repository: REPOSITORY,
        branch: BRANCH,
        source: SHA,
        build: build(),
        inputs,
        executable: EXE,
        artifact_sha256: HASH,
        artifact_length: Some(123),
        parent: PARENT,
        child: CHILD,
        workload: WORKLOAD,
        approval_reference: "inert-review-1",
        limits: LIMITS,
    }
}
fn record() -> CompilerArtifact<'static> {
    CompilerArtifact {
        build: build(),
        manifest_path: r"C:\inert\engine\Cargo.toml",
        target_kind: &["test"],
        executable: Some(EXE),
    }
}
fn valid(m: &Manifest<'_>) -> bool {
    validate_manifest(m, &expected(&inputs())).is_ok()
}

#[test]
fn supported_manifest_is_structurally_valid() {
    assert!(valid(&manifest(&inputs())));
}
#[test]
fn unsupported_schema_is_rejected() {
    let i = inputs();
    let mut m = manifest(&i);
    m.schema = 2;
    assert!(!valid(&m));
}
#[test]
fn missing_source_identity_is_rejected() {
    let i = inputs();
    let mut m = manifest(&i);
    m.source = "";
    assert!(!valid(&m));
}
#[test]
fn source_sha_requires_exact_lower_hex_and_reviewed_value() {
    let i = inputs();
    for bad in [
        "a",
        "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        "gggggggggggggggggggggggggggggggggggggggg",
        "cccccccccccccccccccccccccccccccccccccccc",
    ] {
        let mut m = manifest(&i);
        m.source = bad;
        assert!(!valid(&m));
    }
}
#[test]
fn artifact_hash_requires_64_lower_hex() {
    let i = inputs();
    let upper = "B".repeat(64);
    let nonhex = "g".repeat(64);
    for bad in ["", "b", upper.as_str(), nonhex.as_str()] {
        let mut m = manifest(&i);
        m.artifact_sha256 = bad;
        assert!(!valid(&m));
    }
}
#[test]
fn lengths_outside_nonnegative_u64_are_rejected() {
    let i = inputs();
    for bad in [None, Some(-1), Some(i128::from(u64::MAX) + 1)] {
        let mut m = manifest(&i);
        m.artifact_length = bad;
        assert!(!valid(&m));
    }
}
#[test]
fn length_domain_boundaries_are_representable() {
    let i = inputs();
    for length in [0, i128::from(u64::MAX)] {
        let mut m = manifest(&i);
        m.artifact_length = Some(length);
        assert!(valid(&m));
    }
}
#[test]
fn repository_branch_and_target_are_exact() {
    let i = inputs();
    let mut m = manifest(&i);
    m.repository = "other";
    assert!(!valid(&m));
    m = manifest(&i);
    m.branch = "main";
    assert!(!valid(&m));
    m = manifest(&i);
    m.build.target = "other";
    assert!(!valid(&m));
}
#[test]
fn build_profile_and_native_toolchain_are_required() {
    let i = inputs();
    let changes: &[fn(&mut Build<'_>)] = &[
        |b| b.package = "other",
        |b| b.package_id = "other",
        |b| b.profile = "debug",
        |b| b.triple = "x86_64-unknown-linux-gnu",
        |b| b.compiler_release = "nightly",
        |b| b.compiler_commit = "",
        |b| b.cargo = "",
        |b| b.linker = "",
        |b| b.sdk = "",
        |b| b.configuration_sha256 = "",
        |b| b.lock_sha256 = "",
        |b| b.arguments = &["test"],
    ];
    for change in changes {
        let mut m = manifest(&i);
        change(&mut m.build);
        assert!(!valid(&m));
    }
}
#[test]
fn different_well_formed_configuration_is_not_reviewed_configuration() {
    let i = inputs();
    let different = "c".repeat(64);
    let mut m = manifest(&i);
    m.build.configuration_sha256 = &different;
    assert!(!valid(&m));
}
#[test]
fn missing_extra_duplicate_or_changed_inputs_are_rejected() {
    let baseline = inputs();
    let mut variants = vec![
        baseline[1..].to_vec(),
        baseline.clone(),
        baseline.clone(),
        baseline.clone(),
    ];
    variants[1].push(baseline[0].clone());
    variants[2][0].sha256 = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    variants[3].push(Input {
        path: "unreviewed.rs",
        sha256: HASH,
    });
    for bad in variants {
        assert!(!valid(&manifest(&bad)));
    }
}
#[test]
fn input_order_is_not_identity_and_reviewed_additions_are_supported() {
    let mut i = inputs();
    i.push(Input {
        path: "tests/support/future_identity.rs",
        sha256: HASH,
    });
    let mut reverse = i.clone();
    reverse.reverse();
    assert_eq!(
        validate_manifest(&manifest(&reverse), &expected(&i)),
        Ok(())
    );
}
#[test]
fn invalid_expected_input_policy_is_not_a_bypass() {
    let i = inputs();
    let mut e = expected(&i);
    e.inputs = &[];
    assert!(validate_manifest(&manifest(&[]), &e).is_err());
    e = expected(&i);
    e.source = "";
    assert!(validate_manifest(&manifest(&i), &e).is_err());
    e = expected(&i);
    e.build.profile = "debug";
    let mut m = manifest(&i);
    m.build.profile = "debug";
    assert!(validate_manifest(&m, &e).is_err());
}
#[test]
fn workload_and_both_exact_selectors_are_required() {
    let i = inputs();
    let mut m = manifest(&i);
    m.parent = &["--ignored"];
    assert!(!valid(&m));
    m = manifest(&i);
    m.child = PARENT;
    assert!(!valid(&m));
    m = manifest(&i);
    m.workload = "other";
    assert!(!valid(&m));
}
#[test]
fn approval_reference_requires_bounded_nonblank_representation() {
    let i = inputs();
    let long = "x".repeat(1025);
    for bad in ["", " ", "review\nforged", long.as_str()] {
        let mut m = manifest(&i);
        m.approval_reference = bad;
        assert!(!valid(&m));
    }
    let boundary = "x".repeat(1024);
    let mut m = manifest(&i);
    m.approval_reference = &boundary;
    assert!(valid(&m));
}
#[test]
fn lexical_paths_reject_outside_ambiguous_or_non_executable_forms() {
    let i = inputs();
    for bad in [
        "",
        "fixture.exe",
        r"\\host\share\fixture.exe",
        r"C:\inert\engine\target\release\deps\..\fixture.exe",
        r"C:\inert\engine\target\release\deps\fixture.exe:stream",
        r"C:\inert\engine\target\release\deps\NUL.exe",
        r"C:\other\target\release\deps\fixture.exe",
        r"C:\inert\engine\target\release\deps\fixture.ps1",
        r"C:\inert\engine\target\release\deps\fixture.exe.",
    ] {
        let mut m = manifest(&i);
        m.executable = bad;
        assert!(!valid(&m), "{bad}");
    }
}
#[test]
fn lockfile_identity_and_limits_must_agree() {
    let mut i = inputs();
    i[1].sha256 = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    assert!(validate_manifest(&manifest(&i), &expected(&i)).is_err());
    let i = inputs();
    let mut m = manifest(&i);
    m.limits.retries = 1;
    assert!(!valid(&m));
}
#[test]
fn one_matching_record_is_returned_without_approval_or_io() {
    let r = [record()];
    let i = inputs();
    assert!(std::ptr::eq(
        select_artifact(true, &r, &expected(&i)).unwrap(),
        &r[0]
    ));
}
#[test]
fn no_matching_record_is_rejected() {
    assert_eq!(
        select_artifact(true, &[], &expected(&inputs())).unwrap_err(),
        Error::NoCandidate
    );
}
#[test]
fn duplicate_matching_records_are_ambiguous() {
    assert_eq!(
        select_artifact(true, &[record(), record()], &expected(&inputs())).unwrap_err(),
        Error::Ambiguous
    );
}
#[test]
fn wrong_package_is_rejected() {
    let mut r = record();
    r.build.package_id = "other";
    assert!(select_artifact(true, &[r], &expected(&inputs())).is_err());
}
#[test]
fn wrong_target_is_rejected() {
    let mut r = record();
    r.build.target = "other";
    assert!(select_artifact(true, &[r], &expected(&inputs())).is_err());
    let mut r = record();
    r.target_kind = &["lib"];
    assert!(select_artifact(true, &[r], &expected(&inputs())).is_err());
}
#[test]
fn wrong_profile_and_configuration_are_rejected() {
    let mut r = record();
    r.build.profile = "debug";
    assert!(select_artifact(true, &[r], &expected(&inputs())).is_err());
    let mut r = record();
    r.build.configuration_sha256 =
        "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    assert!(select_artifact(true, &[r], &expected(&inputs())).is_err());
}
#[test]
fn missing_executable_or_wrong_manifest_path_is_rejected() {
    let mut r = record();
    r.executable = None;
    assert!(select_artifact(true, &[r], &expected(&inputs())).is_err());
    let mut r = record();
    r.manifest_path = r"C:\other\Cargo.toml";
    assert!(select_artifact(true, &[r], &expected(&inputs())).is_err());
}
#[test]
fn failed_build_cannot_select_a_valid_looking_record() {
    assert_eq!(
        select_artifact(false, &[record()], &expected(&inputs())).unwrap_err(),
        Error::BuildFailed
    );
}
#[test]
fn mixed_records_select_same_candidate_in_any_order() {
    let good = record();
    let mut other = record();
    other.build.target = "unrelated";
    for records in [[good.clone(), other.clone()], [other, good]] {
        let selected = select_artifact(true, &records, &expected(&inputs())).unwrap();
        assert_eq!(selected.build.target, "equity_supervised");
        assert_eq!(selected.executable, Some(EXE));
    }
}
#[test]
fn selection_has_no_filename_fallback() {
    let mut r = record();
    r.build.package_id = "wrong-but-identical-filename";
    assert_eq!(
        select_artifact(true, &[r], &expected(&inputs())).unwrap_err(),
        Error::NoCandidate
    );
}
#[test]
fn malformed_relevant_metadata_is_not_hidden_by_another_good_record() {
    let mut r = record();
    r.executable = None;
    assert!(select_artifact(true, &[record(), r], &expected(&inputs())).is_err());
}

#[test]
fn conflicting_package_name_for_same_id_is_rejected_in_either_order() {
    let good = record();
    let mut conflicting = record();
    conflicting.build.package = "inconsistent-name-for-same-package-id";
    for records in [[good.clone(), conflicting.clone()], [conflicting, good]] {
        assert!(select_artifact(true, &records, &expected(&inputs())).is_err());
    }
}
