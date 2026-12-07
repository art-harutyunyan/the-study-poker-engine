use std::process::{Command, Output};

// Real process checks only use help, invalid inputs or the debug guard.
// No invocation in this target may reach a full-equity calculation.
fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_equity-calculator"))
        .args(args)
        .output()
        .expect("CLI process starts")
}

#[test]
fn actual_help_succeeds_on_stdout_without_calculation() {
    let result = cli(&["--help"]);
    assert!(result.status.success());
    assert!(result.stderr.is_empty());
    let text = String::from_utf8(result.stdout).unwrap();
    for expected in [
        "--json",
        "As Kh Qc Qd",
        "exact",
        "87o",
        "115",
        "cooperative",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
}

#[test]
fn actual_invalid_inputs_fail_on_stderr_with_empty_stdout() {
    for args in [
        vec![],
        vec!["As", "Kh", "Qc"],
        vec!["As", "Kh", "Qc", "Qd", "2c"],
        vec!["--unknown"],
        vec!["--help", "--json"],
        vec!["--json", "--json", "As", "Kh", "Qc", "Qd"],
        vec!["87o", "Kh", "Qc", "Qd"],
        vec!["As", "As", "Qc", "Qd"],
        vec!["As", "Kh", "Qc", "Kh"],
        vec!["As", "Kh", "Qx", "Qd"],
    ] {
        let result = cli(&args);
        assert!(!result.status.success(), "{args:?}");
        assert!(result.stdout.is_empty(), "{args:?}");
        assert!(
            String::from_utf8(result.stderr)
                .unwrap()
                .starts_with("error:")
        );
    }
}

#[test]
fn actual_debug_binary_rejects_a_valid_matchup() {
    // Also safe under cargo test --release: omit this process invocation there.
    if cfg!(debug_assertions) {
        let result = cli(&["--json", "As", "Kh", "Qc", "Qd"]);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert!(
            String::from_utf8(result.stderr)
                .unwrap()
                .contains("--release")
        );
    }
}
