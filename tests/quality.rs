use study_poker_engine::cards::Card;
use study_poker_engine::cfr::BinaryStrategy;
use study_poker_engine::game::{GameConfig, Position, SeatId};
use study_poker_engine::hu_cfr::results::BbConversion;
use study_poker_engine::hu_cfr::{InformationSets, Profile, ReferenceModel};
use study_poker_engine::verification::{best_response as br, policy_value as pv, quality::*};

fn config() -> GameConfig {
    GameConfig::new(SeatId::new(17), SeatId::new(42), 1000, 50, 100).unwrap()
}
fn policy(q: [f64; 2], c: [f64; 2], partition: bool) -> pv::FrozenPolicy {
    let anchor = Card::parse("As").unwrap();
    let index = InformationSets::new(config());
    pv::FrozenPolicy::from_profile(
        Profile::new(
            index.clone(),
            index.keys().iter().cloned().map(|key| {
                let group = usize::from(partition && key.own_hand().mask() & anchor.mask() != 0);
                let p = if key.position() == Position::SmallBlindButton {
                    q[group]
                } else {
                    c[group]
                };
                (key, BinaryStrategy::new([1.0 - p, p]).unwrap())
            }),
        )
        .unwrap(),
    )
}
fn close(x: f64, y: f64) {
    assert!((x - y).abs() <= 1e-7, "{x} != {y}");
}

#[test]
fn actual_reference_metrics_compose_matching_evidence_and_reject_mismatches() {
    let cfg = config();
    let anchor = Card::parse("As").unwrap();
    let mut response_work = br::ResponseBudget::new(0, 13_158).unwrap();
    let mut terminal_work = pv::VerificationBudget::new(0, 18).unwrap();
    let mut bundles = Vec::new();
    for (original, model, nash, exploitability) in [
        (
            policy([0.5; 2], [0.5; 2], false),
            ReferenceModel::constant(cfg, 0.0).unwrap(),
            75.0,
            37.5,
        ),
        (
            policy([0.5; 2], [0.5; 2], false),
            ReferenceModel::constant(cfg, -200.0).unwrap(),
            75.0,
            37.5,
        ),
        (
            policy([0.0; 2], [1.0; 2], false),
            ReferenceModel::constant(cfg, -200.0).unwrap(),
            0.0,
            0.0,
        ),
        (
            policy([0.25, 0.75], [0.5, 0.125], true),
            ReferenceModel::card_partition(cfg, anchor, [[50.0, -200.0], [300.0, 0.0]]).unwrap(),
            5075.0 / 52.0,
            5075.0 / 104.0,
        ),
    ] {
        let baseline = pv::evaluate_analytic(&original, &model, &mut terminal_work).unwrap();
        let sb = br::evaluate_analytic(
            &original,
            Position::SmallBlindButton,
            &model,
            &mut response_work,
        )
        .unwrap();
        let bb = br::evaluate_analytic(&original, Position::BigBlind, &model, &mut response_work)
            .unwrap();
        let sb_terminal = pv::evaluate_analytic(
            &pv::FrozenPolicy::from_profile(sb.profile().clone()),
            &model,
            &mut terminal_work,
        )
        .unwrap();
        let bb_terminal = pv::evaluate_analytic(
            &pv::FrozenPolicy::from_profile(bb.profile().clone()),
            &model,
            &mut terminal_work,
        )
        .unwrap();
        let sb_check = br::verify_response(&sb, &sb_terminal, Some(1e-7)).unwrap();
        let bb_check = br::verify_response(&bb, &bb_terminal, Some(1e-7)).unwrap();
        let metric =
            compose_diagnostic(&baseline, &sb, &sb_check, &bb, &bb_check, Some([1e-7; 2])).unwrap();
        close(metric.nashconv().chips(), nash);
        close(metric.exploitability().chips(), exploitability);
        assert_eq!(metric.original().profile(), original.profile());
        assert_eq!(metric.reference_identity(), Some(model.identity()));
        assert_eq!(
            metric.provenance(),
            br::ResponseProvenance::VerifiedSyntheticModel
        );
        assert_eq!(
            metric.numerical_status(),
            NumericalStatus::UncertifiedInputAccuracy
        );
        assert_eq!(
            metric.exploitability().big_blinds(),
            BbConversion::Value(metric.exploitability().chips() / 100.0)
        );
        close(
            metric.responses()[0].chips() + metric.responses()[1].chips(),
            nash,
        );
        close(
            metric.gains()[0].gain().chips() + metric.gains()[1].gain().chips(),
            nash,
        );
        assert_eq!(metric.workload(), pv::VerificationWorkload::default());
        assert_eq!(metric.engine_originated_equity_calculations(), 0);
        assert!(matches!(
            compose_average_candidate(&baseline, &sb, &sb_check, &bb, &bb_check, None),
            Err(QualityError::CandidateTiming)
        ));
        assert!(compose_diagnostic(&baseline, &sb, &sb_check, &sb, &sb_check, None).is_err());
        assert!(compose_diagnostic(&baseline, &bb, &bb_check, &sb, &sb_check, None).is_err());
        assert!(compose_diagnostic(&baseline, &sb, &bb_check, &bb, &sb_check, None).is_err());
        assert!(
            compose_diagnostic(
                &baseline,
                &sb,
                &sb_check,
                &bb,
                &bb_check,
                Some([f64::NAN, 0.0])
            )
            .is_err()
        );
        bundles.push((baseline, sb, sb_check, bb, bb_check));
    }
    let (base0, sb0, sc0, bb0, bc0) = &bundles[0];
    let (base1, _, _, bb1, bc1) = &bundles[1];
    assert!(matches!(
        compose_diagnostic(base0, sb0, sc0, bb1, bc1, None),
        Err(QualityError::ModelMismatch)
    ));
    assert!(matches!(
        compose_diagnostic(base1, sb0, sc0, bb0, bc0, None),
        Err(QualityError::ModelMismatch)
    ));
    let (base2, _, _, bb2, bc2) = &bundles[2];
    assert!(matches!(
        compose_diagnostic(base0, sb0, sc0, bb2, bc2, None),
        Err(QualityError::Identity)
    ));
    assert!(matches!(
        compose_diagnostic(base2, sb0, sc0, bb0, bc0, None),
        Err(QualityError::Identity)
    ));
    assert_eq!(response_work.used().analytic_terms, 13_158);
    assert_eq!(terminal_work.used().analytic_terms, 18);
    assert_eq!(response_work.used().pair_visits, 0);
    assert_eq!(response_work.used().callback_attempts, 0);
    assert_eq!(terminal_work.used().pair_visits, 0);
    assert_eq!(terminal_work.used().callback_attempts, 0);
    assert!(response_work.used().analytic_terms + terminal_work.used().analytic_terms <= 15_000);
}
