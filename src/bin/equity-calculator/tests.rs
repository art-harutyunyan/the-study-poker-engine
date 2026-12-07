use super::*;

fn args(tokens: &[&str]) -> Vec<String> {
    tokens.iter().map(|s| (*s).into()).collect()
}

#[test]
fn accepts_exact_cards_and_json_with_canonical_engine_identity() {
    for tokens in [
        vec!["As", "Kh", "Qc", "Qd"],
        vec!["--json", "8s", "7h", "Kc", "2c"],
        vec!["Ac", "Ad", "Ah", "As", "--json"],
    ] {
        let Invocation::Calculate(request) = parse_args(&args(&tokens)).unwrap() else {
            panic!("expected calculation");
        };
        assert_eq!(request.json, tokens.contains(&"--json"));
        let expected: Vec<_> = tokens.iter().filter(|s| **s != "--json").copied().collect();
        assert_eq!(request.cards.map(|c| c.to_string()).as_slice(), expected);
        assert!(request.hero.compatible(request.opponent));
    }
}

#[test]
fn help_must_be_requested_alone() {
    assert!(matches!(
        parse_args(&args(&["--help"])),
        Ok(Invocation::Help)
    ));
    for tokens in [
        vec!["--help", "--help"],
        vec!["--json", "--help"],
        vec!["--help", "As", "Kh", "Qc", "Qd"],
    ] {
        assert!(parse_args(&args(&tokens)).is_err());
    }
}

#[test]
fn rejects_wrong_arity_and_unknown_repeated_or_conflicting_options() {
    for tokens in [
        vec![],
        vec!["As", "Kh", "Qc"],
        vec!["As", "Kh", "Qc", "Qd", "2c"],
        vec!["--unknown", "As", "Kh", "Qc", "Qd"],
        vec!["--json", "--json", "As", "Kh", "Qc", "Qd"],
        vec!["--json=1", "As", "Kh", "Qc", "Qd"],
    ] {
        assert!(parse_args(&args(&tokens)).is_err(), "{tokens:?}");
    }
}

#[test]
fn rejects_invalid_cards_and_abstract_hand_categories_without_correction() {
    for token in [
        "1s", "AX", "as", "AS", "10s", " As", "As ", "🂡", "87o", "K2s", "AA", "AKs", "",
    ] {
        let error = parse_args(&args(&[token, "Kh", "Qc", "Qd"])).unwrap_err();
        assert!(error.contains("card 1"), "{token:?}: {error}");
        assert!(error.contains("exact"), "{error}");
    }
}

#[test]
fn rejects_duplicate_cards_within_either_hand_and_across_hands() {
    for tokens in [
        ["As", "As", "Qc", "Qd"],
        ["As", "Kh", "Qc", "Qc"],
        ["As", "Kh", "As", "Qd"],
        ["As", "Kh", "Qc", "Kh"],
    ] {
        let error = parse_args(&args(&tokens)).unwrap_err();
        assert!(
            error.contains("duplicate") || error.contains("shared"),
            "{error}"
        );
    }
}

// Analytic presentation fixture: 1 win, 2 losses, 1 tie, so equities are 3/8 and 5/8.
// This is not a constructible production EquityResult or a genuine matchup.
fn fixture() -> Report {
    Report {
        wins: 1,
        losses: 2,
        ties: 1,
        total: 4,
        hero_equity: 0.375,
        opponent_equity: 0.625,
        elapsed: Duration::from_micros(12345),
    }
}

#[test]
fn help_and_validation_never_call_calculator_in_either_build_mode() {
    for release in [false, true] {
        let help = run(&args(&["--help"]), release, |_, _| {
            panic!("help must not calculate")
        })
        .unwrap();
        for expected in [
            "--json",
            "As Kh Qc Qd",
            "exact",
            "87o",
            "115",
            "cooperative",
        ] {
            assert!(help.contains(expected), "missing {expected}: {help}");
        }
        for invalid in [
            vec!["As", "Kh", "Qc"],
            vec!["As", "As", "Qc", "Qd"],
            vec!["As", "Kh", "As", "Qd"],
            vec!["1s", "Kh", "Qc", "Qd"],
            vec!["--json", "--json", "As", "Kh", "Qc", "Qd"],
        ] {
            assert!(
                run(&args(&invalid), release, |_, _| panic!(
                    "invalid input must not calculate"
                ))
                .is_err()
            );
        }
    }
}

#[test]
fn genuine_debug_invocation_is_rejected_after_validation() {
    let error = run(&args(&["As", "Kh", "Qc", "Qd"]), false, |_, _| {
        panic!("debug must not calculate")
    })
    .unwrap_err();
    assert!(error.contains("--release"), "{error}");
    let invalid = run(&args(&["1s", "Kh", "Qc", "Qd"]), false, |_, _| {
        panic!("invalid input")
    })
    .unwrap_err();
    assert!(invalid.contains("card 1"), "{invalid}");
}

#[test]
fn human_output_distinguishes_win_percentage_from_half_tie_equity() {
    let output = run(&args(&["As", "Kh", "Qc", "Qd"]), true, |hero, opponent| {
        assert_eq!(hero.cards().map(|c| c.to_string()), ["Kh", "As"]);
        assert_eq!(opponent.cards().map(|c| c.to_string()), ["Qc", "Qd"]);
        Ok(fixture())
    })
    .unwrap();
    for expected in [
        "Player 1: As Kh",
        "Player 2: Qc Qd",
        "25.0000%",
        "50.0000%",
        "37.5000%",
        "62.5000%",
        "Player 1 wins: 1",
        "Player 2 wins: 2",
        "Ties: 1",
        "Total boards: 4",
        "Calculation time: 12.345 ms",
        "Method: Exact preflop heads-up enumeration",
    ] {
        assert!(output.contains(expected), "missing {expected}: {output}");
    }
    let win = output
        .lines()
        .find(|line| line.starts_with("Win "))
        .unwrap();
    let loss = output
        .lines()
        .find(|line| line.starts_with("Loss "))
        .unwrap();
    assert!(win.find("25.0000%").unwrap() < win.find("50.0000%").unwrap());
    assert!(loss.find("50.0000%").unwrap() < loss.find("25.0000%").unwrap());
}

#[test]
fn json_is_one_numeric_object_with_canonical_cards_and_full_precision() {
    let output = run(&args(&["--json", "As", "Kh", "Qc", "Qd"]), true, |_, _| {
        Ok(fixture())
    })
    .unwrap();
    assert_eq!(
        output,
        concat!(
            "{\"method\":\"exact_preflop_heads_up_enumeration\",",
            "\"player1\":{\"cards\":[\"As\",\"Kh\"],\"wins\":1,\"losses\":2,\"ties\":1,",
            "\"win_percent\":25,\"loss_percent\":50,\"tie_percent\":25,\"equity_percent\":37.5},",
            "\"player2\":{\"cards\":[\"Qc\",\"Qd\"],\"wins\":2,\"losses\":1,\"ties\":1,",
            "\"win_percent\":50,\"loss_percent\":25,\"tie_percent\":25,\"equity_percent\":62.5},",
            "\"total_boards\":4,\"calculation_ms\":12.345}\n"
        )
    );
    let precise = run(&args(&["--json", "As", "Kh", "Qc", "Qd"]), true, |_, _| {
        let mut report = fixture();
        report.hero_equity = 1.0 / 3.0;
        report.opponent_equity = 2.0 / 3.0;
        Ok(report)
    })
    .unwrap();
    assert!(precise.contains(&format!("\"equity_percent\":{}", (1.0 / 3.0) * 100.0)));
}

#[test]
fn engine_failures_publish_no_result_and_are_never_retried() {
    for error in [
        EquityError::Cancelled {
            completed_boards: 2,
        },
        EquityError::DeadlineExceeded {
            completed_boards: 3,
        },
        EquityError::BoardCountMismatch {
            expected: 1712304,
            observed: 4,
        },
    ] {
        let expected = error.to_string();
        let mut calls = 0;
        let result = run(&args(&["--json", "As", "Kh", "Qc", "Qd"]), true, |_, _| {
            calls += 1;
            Err(error)
        });
        assert_eq!(calls, 1);
        assert_eq!(
            result.unwrap_err(),
            format!("calculation failed: {expected}")
        );
    }
}

#[test]
fn human_percentages_round_only_at_the_four_decimal_display_boundary() {
    let output = run(&args(&["As", "Kh", "Qc", "Qd"]), true, |_, _| {
        let mut report = fixture();
        report.losses = 1;
        report.total = 3;
        report.hero_equity = 0.5;
        report.opponent_equity = 0.5;
        Ok(report)
    })
    .unwrap();
    assert_eq!(output.matches("33.3333%").count(), 6);
    assert_eq!(output.matches("50.0000%").count(), 2);
}

#[test]
fn every_canonical_card_is_safe_in_json_and_inputs_keep_their_display_order() {
    for start in 0..52_u8 {
        let cards = [0, 1, 2, 3].map(|offset| {
            Card::try_from_id((start + offset) % 52)
                .unwrap()
                .to_string()
        });
        let mut tokens = vec!["--json".to_string()];
        tokens.extend(cards.clone());
        let output = run(&tokens, true, |_, _| Ok(fixture())).unwrap();
        assert!(output.starts_with('{') && output.ends_with("}\n"));
        assert_eq!(output.lines().count(), 1);
        assert!(output.contains(&format!("\"cards\":[\"{}\",\"{}\"]", cards[0], cards[1])));
        assert!(output.contains(&format!("\"cards\":[\"{}\",\"{}\"]", cards[2], cards[3])));
        assert!(!output.contains("NaN") && !output.contains("inf"));
    }
}
