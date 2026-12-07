//! Isolated T01.1 policy on supplied typed data. No I/O, process launch or permits.
//!
//! The future adapter must bound raw JSON to 16,384 bytes, reject duplicate/unknown
//! keys and parsing ambiguity, and establish trusted expected identities. This
//! module does not parse JSON, hash bytes, inspect paths or establish approval.
//! Text representations are limited to 1,024 UTF-8 bytes. This per-field bound
//! does not enforce the raw manifest's aggregate 16,384-byte limit. Length claims
//! accept the full nonnegative u64 domain, including zero; only integration can
//! compare them with actual executable bytes. Expected inputs must be the reviewed
//! complete closure, not an inventory inferred by this module. Configuration and
//! tool identities are supplied claims compared exactly, not independently measured.
//!
//! Before integration: enforce duplicate/unknown raw keys, raw size/numeric parsing,
//! owner-reviewed manifest digest binding, effective compiler/Cargo/linker/SDK
//! provenance, actual artifact length/hash, native path/object/lease guarantees,
//! launched parent/child binding and all existing authorization/containment gates.
//! This module is imported only by tests/pe3_artifact_policy.rs, not execution code.

pub const REPOSITORY: &str = "https://github.com/art-harutyunyan/the-study-poker-engine.git";
pub const BRANCH: &str = "feature/pe3-heads-up-equity";
pub const WORKLOAD: &str = "As_Kh|Qc_Qd:3.0,As_Ac:10.0,2c_3d:0.0|max=1";
pub const BUILD_ARGS: &[&str] = &[
    "test",
    "--release",
    "--locked",
    "--no-run",
    "--test",
    "equity_supervised",
    "--message-format=json",
];
pub const PARENT: &[&str] = &[
    "pe3_public_range_supervisor",
    "--ignored",
    "--exact",
    "--nocapture",
    "--test-threads=1",
];
pub const CHILD: &[&str] = &[
    "pe3_public_range_child",
    "--ignored",
    "--exact",
    "--nocapture",
    "--test-threads=1",
];
pub const REQUIRED_INPUTS: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "src/lib.rs",
    "src/cards.rs",
    "src/combos.rs",
    "src/evaluator.rs",
    "src/equity.rs",
    "src/ranges.rs",
    "tests/equity_supervised.rs",
    "tests/support/pe3_supervisor.rs",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Build<'a> {
    pub package: &'a str,
    /// Opaque Cargo package ID; supplied expected value must come from reviewed preparation.
    pub package_id: &'a str,
    pub target: &'a str,
    pub triple: &'a str,
    pub profile: &'a str,
    pub compiler_release: &'a str,
    pub compiler_commit: &'a str,
    pub cargo: &'a str,
    pub linker: &'a str,
    pub sdk: &'a str,
    pub configuration_sha256: &'a str,
    pub lock_sha256: &'a str,
    pub arguments: &'a [&'a str],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input<'a> {
    pub path: &'a str,
    pub sha256: &'a str,
}

#[derive(Clone, Debug)]
pub struct Expected<'a> {
    pub source: &'a str,
    pub root: &'a str,
    pub build: Build<'a>,
    /// Reviewed complete closure, including future additional support files.
    pub inputs: &'a [Input<'a>],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    pub cooperative_ms: u64,
    pub child_hard_ms: u64,
    pub outer_ms: u64,
    pub memory_bytes: u64,
    pub output_bytes: u64,
    pub reserve_bytes: u64,
    pub monitor_gap_ms: u64,
    pub matchups: u64,
    pub children: u64,
    pub retries: u64,
}

pub const LIMITS: Limits = Limits {
    cooperative_ms: 115000,
    child_hard_ms: 120000,
    outer_ms: 130000,
    memory_bytes: 536870912,
    output_bytes: 1048576,
    reserve_bytes: 65536,
    monitor_gap_ms: 250,
    matchups: 1,
    children: 1,
    retries: 0,
};

#[derive(Clone, Debug)]
pub struct Manifest<'a> {
    pub schema: u32,
    pub repository: &'a str,
    pub branch: &'a str,
    pub source: &'a str,
    pub build: Build<'a>,
    pub inputs: &'a [Input<'a>],
    pub executable: &'a str,
    pub artifact_sha256: &'a str,
    /// Decoded integer claim; checked for the nonnegative u64 domain, not actual file size.
    pub artifact_length: Option<i128>,
    pub parent: &'a [&'a str],
    pub child: &'a [&'a str],
    pub workload: &'a str,
    pub approval_reference: &'a str,
    pub limits: Limits,
}

/// Normalized, inert metadata, not a raw Cargo JSON message. Build provenance
/// fields must be joined by the future adapter; Cargo JSON alone lacks them.
#[derive(Clone, Debug)]
pub struct CompilerArtifact<'a> {
    pub build: Build<'a>,
    pub manifest_path: &'a str,
    pub target_kind: &'a [&'a str],
    pub executable: Option<&'a str>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Invalid(&'static str),
    BuildFailed,
    NoCandidate,
    Ambiguous,
}

/// Structural agreement only. Success is neither approval nor execution authority.
pub fn validate_manifest(manifest: &Manifest<'_>, expected: &Expected<'_>) -> Result<(), Error> {
    validate_expected(expected)?;
    if manifest.schema != 1 {
        return Err(Error::Invalid("schema"));
    }
    if manifest.repository != REPOSITORY || manifest.branch != BRANCH {
        return Err(Error::Invalid("repository"));
    }
    if !hex(manifest.source, 40) || manifest.source != expected.source {
        return Err(Error::Invalid("source"));
    }
    if manifest.build != expected.build {
        return Err(Error::Invalid("build"));
    }
    if !input_list(manifest.inputs)
        || manifest.inputs.len() != expected.inputs.len()
        || manifest
            .inputs
            .iter()
            .any(|input| !expected.inputs.contains(input))
    {
        return Err(Error::Invalid("build inputs"));
    }
    if !executable_path(manifest.executable, expected.root) {
        return Err(Error::Invalid("artifact path"));
    }
    if !hex(manifest.artifact_sha256, 64) {
        return Err(Error::Invalid("artifact hash"));
    }
    if !manifest
        .artifact_length
        .is_some_and(|length| u64::try_from(length).is_ok())
    {
        return Err(Error::Invalid("artifact length"));
    }
    if manifest.parent != PARENT || manifest.child != CHILD || manifest.workload != WORKLOAD {
        return Err(Error::Invalid("workload"));
    }
    if !text(manifest.approval_reference) {
        return Err(Error::Invalid("approval reference"));
    }
    if manifest.limits != LIMITS {
        return Err(Error::Invalid("limits"));
    }
    Ok(())
}

/// Returns an unapproved borrowed record; never discovers or opens an artifact.
pub fn select_artifact<'a, 'data>(
    succeeded: bool,
    records: &'a [CompilerArtifact<'data>],
    expected: &Expected<'_>,
) -> Result<&'a CompilerArtifact<'data>, Error> {
    if !succeeded {
        return Err(Error::BuildFailed);
    }
    validate_expected(expected)?;
    let mut selected = None;
    let mut count = 0;
    for record in records {
        if !text(record.build.package_id)
            || !text(record.build.package)
            || !text(record.build.target)
        {
            return Err(Error::Invalid("artifact record identity"));
        }
        if record.build.package_id == expected.build.package_id
            && record.build.package != expected.build.package
        {
            return Err(Error::Invalid("inconsistent package identity"));
        }
        // Unrelated packages/targets are normal in a Cargo build stream. They are
        // never a fallback. A relevant but invalid record cannot be hidden by a good one.
        if record.build.package_id != expected.build.package_id
            || record.build.package != expected.build.package
            || record.build.target != expected.build.target
        {
            continue;
        }
        if record.build != expected.build
            || record.target_kind != ["test"]
            || record.manifest_path != format!("{}\\Cargo.toml", expected.root)
            || !record
                .executable
                .is_some_and(|path| executable_path(path, expected.root))
        {
            return Err(Error::Invalid("matching artifact metadata"));
        }
        count += 1;
        selected = Some(record);
    }
    match (count, selected) {
        (0, _) => Err(Error::NoCandidate),
        (1, Some(record)) => Ok(record),
        _ => Err(Error::Ambiguous),
    }
}

fn hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn text(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 1024
        && value.trim() == value
        && !value.chars().any(char::is_control)
}

fn component(value: &str) -> bool {
    if !text(value)
        || value.ends_with(['.', ' '])
        || value.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|'])
    {
        return false;
    }
    let stem = value.split('.').next().unwrap_or("").to_ascii_uppercase();
    !matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        && !(stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9'))
}

// Lexical representation only: no claim about reparse points, file existence,
// case/alias equivalence, NTFS identity, effective configuration or approval.
fn local_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    text(path)
        && bytes.len() > 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && bytes[2] == b'\\'
        && path[3..].split('\\').all(component)
}

fn executable_path(path: &str, root: &str) -> bool {
    let prefix = format!("{root}\\target\\release\\deps\\");
    local_path(path)
        && path
            .strip_prefix(&prefix)
            .is_some_and(|leaf| !leaf.contains('\\') && leaf.ends_with(".exe"))
}

fn input_list(inputs: &[Input<'_>]) -> bool {
    let mut seen = std::collections::HashSet::new();
    inputs.iter().all(|input| {
        text(input.path)
            && input.path.split('/').all(component)
            && hex(input.sha256, 64)
            && seen.insert(input.path)
    })
}

fn validate_expected(expected: &Expected<'_>) -> Result<(), Error> {
    let b = &expected.build;
    if !hex(expected.source, 40)
        || !local_path(expected.root)
        || b.package != "study-poker-engine"
        || !text(b.package_id)
        || b.target != "equity_supervised"
        || b.triple != "x86_64-pc-windows-msvc"
        || b.profile != "release"
        || b.compiler_release != "1.100.1"
        || !hex(b.compiler_commit, 40)
        || !text(b.cargo)
        || !text(b.linker)
        || !text(b.sdk)
        || !hex(b.configuration_sha256, 64)
        || !hex(b.lock_sha256, 64)
        || b.arguments != BUILD_ARGS
        || !input_list(expected.inputs)
        || REQUIRED_INPUTS
            .iter()
            .any(|path| !expected.inputs.iter().any(|input| input.path == *path))
        || !expected
            .inputs
            .iter()
            .any(|input| input.path == "Cargo.lock" && input.sha256 == b.lock_sha256)
    {
        return Err(Error::Invalid("expected policy"));
    }
    Ok(())
}
