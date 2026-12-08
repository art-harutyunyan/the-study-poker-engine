use study_poker_engine::cards::Card;
use study_poker_engine::chance::{
    ActionPolicy, CallDistribution, ChanceError, PolicyRole, PrivateDeal, ShoveDistribution,
};
use study_poker_engine::combos::{Combo, all_combos};
use study_poker_engine::game::{
    Action, ActionRecord, GameConfig, GameState, Position, SeatId, ShowdownOutcome,
};
use study_poker_engine::information::{InformationError, InternalGameContext, Observation};

fn hand(a: &str, b: &str) -> Combo {
    Combo::new(Card::parse(a).unwrap(), Card::parse(b).unwrap()).unwrap()
}
fn config(s: u64, small: u64, big: u64, sb: u8, bb: u8) -> GameConfig {
    GameConfig::new(SeatId::new(sb), SeatId::new(bb), s, small, big).unwrap()
}
fn initial() -> GameState {
    GameState::new(config(1000, 50, 100, 17, 42)).unwrap()
}
fn response() -> GameState {
    initial()
        .apply_action(SeatId::new(17), Action::Shove)
        .unwrap()
}
fn called() -> GameState {
    response()
        .apply_action(SeatId::new(42), Action::Call)
        .unwrap()
}
fn policy(role: PolicyRole) -> ActionPolicy {
    ActionPolicy::new(
        role,
        all_combos().map(|h| {
            (
                h,
                if h == hand("Jc", "Jd") {
                    1.0
                } else if h == hand("Tc", "Td") {
                    0.5
                } else {
                    0.0
                },
            )
        }),
    )
    .unwrap()
}

#[test]
fn initial_and_response_observations_expose_only_legitimate_public_values() {
    let sb = hand("As", "Kh");
    let bb = hand("Qc", "Qd");
    for (state, actor, own, position, remaining, contributions, pot, legal, history) in [
        (
            initial(),
            SeatId::new(17),
            sb,
            Position::SmallBlindButton,
            [950, 900],
            [50, 100],
            150,
            vec![Action::Fold, Action::Shove],
            vec![],
        ),
        (
            response(),
            SeatId::new(42),
            bb,
            Position::BigBlind,
            [0, 900],
            [1000, 100],
            1100,
            vec![Action::Fold, Action::Call],
            vec![ActionRecord::new(SeatId::new(17), Action::Shove)],
        ),
    ] {
        let before = state.clone();
        let observation = Observation::new(&state, actor, own).unwrap();
        assert_eq!(observation.actor(), actor);
        assert_eq!(observation.position(), position);
        assert_eq!(observation.own_hand(), own);
        assert_eq!(observation.config(), state.config());
        assert_eq!(observation.history(), history);
        assert_eq!(observation.legal_actions(), legal);
        for (i, p) in [Position::SmallBlindButton, Position::BigBlind]
            .into_iter()
            .enumerate()
        {
            assert_eq!(observation.remaining(p), remaining[i]);
            assert_eq!(observation.contribution(p), contributions[i]);
        }
        assert_eq!(observation.pot(), pot);
        assert_eq!(state, before);
    }
}

#[test]
fn wrong_actor_and_nondecision_states_have_no_observation_or_key() {
    assert!(matches!(
        Observation::new(&initial(), SeatId::new(42), hand("Qc", "Qd")),
        Err(InformationError::WrongActor { .. })
    ));
    assert!(matches!(
        Observation::new(&response(), SeatId::new(17), hand("As", "Kh")),
        Err(InformationError::WrongActor { .. })
    ));
    assert!(matches!(
        Observation::new(&initial(), SeatId::new(99), hand("As", "Kh")),
        Err(InformationError::WrongActor { .. })
    ));
    let called = called();
    let mut states = vec![
        called.clone(),
        initial()
            .apply_action(SeatId::new(17), Action::Fold)
            .unwrap(),
        response()
            .apply_action(SeatId::new(42), Action::Fold)
            .unwrap(),
    ];
    for outcome in [
        ShowdownOutcome::SmallBlindWin,
        ShowdownOutcome::BigBlindWin,
        ShowdownOutcome::Tie,
    ] {
        states.push(called.settle_showdown(outcome).unwrap());
    }
    for state in states {
        for actor in [SeatId::new(17), SeatId::new(42)] {
            assert!(matches!(
                Observation::new(&state, actor, hand("As", "Kh")),
                Err(InformationError::NoActingPlayer(_))
            ));
        }
        let context = InternalGameContext::new(
            state,
            PrivateDeal::new(hand("As", "Kh"), hand("Qc", "Qd")).unwrap(),
        )
        .unwrap();
        assert!(matches!(
            context.observation(SeatId::new(17)),
            Err(InformationError::NoActingPlayer(_))
        ));
    }
}

#[test]
fn hidden_opponent_changes_do_not_affect_either_players_information_or_distributions() {
    for (state, actor, position, own, hidden_a, hidden_b) in [
        (
            initial(),
            SeatId::new(17),
            Position::SmallBlindButton,
            hand("As", "Kh"),
            hand("Jc", "Jd"),
            hand("9c", "9d"),
        ),
        (
            response(),
            SeatId::new(42),
            Position::BigBlind,
            hand("Qc", "Qd"),
            hand("Jc", "Jd"),
            hand("9c", "9d"),
        ),
    ] {
        let deal = |hidden| {
            if position == Position::SmallBlindButton {
                PrivateDeal::new(own, hidden)
            } else {
                PrivateDeal::new(hidden, own)
            }
            .unwrap()
        };
        let a = InternalGameContext::new(state.clone(), deal(hidden_a)).unwrap();
        let b = InternalGameContext::new(state.clone(), deal(hidden_b)).unwrap();
        assert_ne!(a.private_deal(), b.private_deal());
        assert_eq!(a.public_state(), b.public_state());
        let first = a.observation(actor).unwrap();
        let second = b.observation(actor).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.information_set(), second.information_set());
        assert_eq!(first.legal_actions(), second.legal_actions());
        assert_eq!(
            first.compatible_prior().collect::<Vec<_>>(),
            second.compatible_prior().collect::<Vec<_>>()
        );
        let own_policy = policy(if position == Position::SmallBlindButton {
            PolicyRole::SmallBlindShove
        } else {
            PolicyRole::BigBlindCall
        });
        assert_eq!(
            first.action_probability(&own_policy).unwrap(),
            second.action_probability(&own_policy).unwrap()
        );
        if position == Position::SmallBlindButton {
            assert_eq!(
                first.calling_distribution(&policy(PolicyRole::BigBlindCall)),
                second.calling_distribution(&policy(PolicyRole::BigBlindCall))
            );
        } else {
            assert_eq!(
                first.shove_posterior(&policy(PolicyRole::SmallBlindShove)),
                second.shove_posterior(&policy(PolicyRole::SmallBlindShove))
            );
        }
        assert_eq!(a.public_state(), &state);
    }
}

#[test]
fn keys_use_canonical_cards_and_value_identity_not_addresses_or_hidden_deals() {
    let state = initial();
    let observation = Observation::new(&state, SeatId::new(17), hand("As", "Kh")).unwrap();
    let reordered = Observation::new(&state.clone(), SeatId::new(17), hand("Kh", "As")).unwrap();
    assert_eq!(observation, reordered);
    assert_eq!(observation.information_set(), reordered.information_set());
    let different = Observation::new(&state, SeatId::new(17), hand("As", "Qh")).unwrap();
    assert_ne!(observation.information_set(), different.information_set());
    // Each legitimate configuration field changes independently.
    for cfg in [
        config(1001, 50, 100, 17, 42),
        config(1000, 51, 100, 17, 42),
        config(1000, 50, 101, 17, 42),
        config(1000, 50, 100, 18, 42),
        config(1000, 50, 100, 17, 43),
        config(1000, 50, 100, 42, 17),
    ] {
        let other = Observation::new(
            &GameState::new(cfg).unwrap(),
            cfg.seat(Position::SmallBlindButton),
            hand("As", "Kh"),
        )
        .unwrap();
        assert_ne!(observation.information_set(), other.information_set());
    }
    let bb = Observation::new(&response(), SeatId::new(42), hand("As", "Kh")).unwrap();
    assert_ne!(observation.information_set(), bb.information_set());
    assert_ne!(observation.history(), bb.history());
    assert_ne!(observation.actor(), bb.actor());
    assert_ne!(observation.legal_actions(), bb.legal_actions());
}

#[test]
fn observed_shove_and_call_wrappers_require_correct_legitimate_decision_and_role() {
    let sb = Observation::new(&initial(), SeatId::new(17), hand("As", "Kh")).unwrap();
    let bb = Observation::new(&response(), SeatId::new(42), hand("Qc", "Qd")).unwrap();
    assert!(matches!(
        sb.shove_posterior(&policy(PolicyRole::SmallBlindShove)),
        Err(InformationError::WrongDecision { .. })
    ));
    assert!(matches!(
        bb.calling_distribution(&policy(PolicyRole::BigBlindCall)),
        Err(InformationError::WrongDecision { .. })
    ));
    assert!(matches!(
        sb.action_probability(&policy(PolicyRole::BigBlindCall)),
        Err(InformationError::Chance(
            ChanceError::WrongPolicyRole { .. }
        ))
    ));
    assert!(matches!(
        bb.action_probability(&policy(PolicyRole::SmallBlindShove)),
        Err(InformationError::Chance(
            ChanceError::WrongPolicyRole { .. }
        ))
    ));
    let zero = |role| ActionPolicy::new(role, all_combos().map(|h| (h, 0.0))).unwrap();
    assert_eq!(
        sb.calling_distribution(&zero(PolicyRole::BigBlindCall)),
        Ok(CallDistribution::NoCalls)
    );
    assert_eq!(
        bb.shove_posterior(&zero(PolicyRole::SmallBlindShove)),
        Ok(ShoveDistribution::UnreachableInformationSet)
    );
    let posterior = bb
        .shove_posterior(&policy(PolicyRole::SmallBlindShove))
        .unwrap();
    let ShoveDistribution::Reached(d) = posterior else {
        panic!("expected reach")
    };
    assert!((d.probability(hand("Jc", "Jd")) - 2.0 / 3.0).abs() < 1e-12);
}

#[test]
fn conditional_error_preserves_original_typed_cause() {
    use std::error::Error;
    let observation = Observation::new(&response(), SeatId::new(42), hand("Qc", "Qd")).unwrap();
    let error = observation
        .shove_posterior(&policy(PolicyRole::BigBlindCall))
        .unwrap_err();
    let expected = ChanceError::WrongPolicyRole {
        expected: PolicyRole::SmallBlindShove,
        actual: PolicyRole::BigBlindCall,
    };
    assert_eq!(
        error.source().unwrap().downcast_ref::<ChanceError>(),
        Some(&expected)
    );
    assert_eq!(error, InformationError::Chance(expected));
    assert!(!error.to_string().is_empty());
}
