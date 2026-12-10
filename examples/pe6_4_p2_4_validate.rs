//! Developer evidence validator. Supplied arithmetic only; no equity execution.
use std::{
    io::{self, Write},
    process::ExitCode,
    time::Duration,
};
use study_poker_engine::{
    cards::Card,
    chance::PrivateDeal,
    combos::Combo,
    game::{GameConfig, SeatId},
    matchup_outcomes::{CanonicalOutcomeRecord, ExactOutcomeCounts},
    matchup_symmetry::{CanonicalMapping, MatchupOrientation, StructuralBudget},
};

#[derive(Clone, Copy)]
struct Case {
    id: char,
    cards: [&'static str; 4],
    tuple: [u8; 4],
    key: u32,
    exchanged: bool,
    orbit: usize,
    self_reversing: bool,
}
fn case(id: char) -> Result<Case, String> {
    let (cards, tuple, key, exchanged, orbit, self_reversing) = match id {
        'A' => (
            ["As", "Kh", "Qc", "Qd"],
            [40, 41, 46, 51],
            1_672_075,
            true,
            24,
            false,
        ),
        'B' => (
            ["Ac", "Kd", "Qh", "Qs"],
            [40, 41, 46, 51],
            1_672_075,
            true,
            24,
            false,
        ),
        'C' => (
            ["Qc", "Qd", "As", "Kh"],
            [40, 41, 46, 51],
            1_672_075,
            false,
            24,
            false,
        ),
        'D' => (
            ["As", "Ah", "Kc", "Kd"],
            [44, 45, 50, 51],
            1_722_473,
            true,
            12,
            false,
        ),
        'E' => (
            ["As", "Ks", "Qh", "Jh"],
            [36, 40, 45, 49],
            1_604_442,
            true,
            24,
            false,
        ),
        'F' => (
            ["As", "Kh", "Ah", "Ks"],
            [44, 49, 45, 48],
            1_727_759,
            false,
            12,
            true,
        ),
        _ => return Err("case must be one of A through F".into()),
    };
    Ok(Case {
        id,
        cards,
        tuple,
        key,
        exchanged,
        orbit,
        self_reversing,
    })
}
fn mapping(c: Case) -> Result<CanonicalMapping, String> {
    let parse = |s| Card::parse(s).map_err(|e| format!("card: {e}"));
    let hand = |a, b| Combo::new(parse(a)?, parse(b)?).map_err(|e| format!("combo: {e}"));
    let deal = PrivateDeal::new(hand(c.cards[0], c.cards[1])?, hand(c.cards[2], c.cards[3])?)
        .map_err(|e| e.to_string())?;
    let mut work = StructuralBudget::new(0, 48, Duration::from_secs(120), 1 << 20)
        .map_err(|e| e.to_string())?;
    let m = CanonicalMapping::new(deal, &mut work).map_err(|e| e.to_string())?;
    if m.canonical().tuple() != c.tuple
        || m.canonical().key() != c.key
        || m.orbit_size() != c.orbit
        || m.is_self_reversing() != c.self_reversing
        || (m.orientation() == MatchupOrientation::Exchanged) != c.exchanged
        || work.usage().transformations != 48
        || work.usage().compatible_visits != 0
        || work.usage().address_checks != 0
    {
        return Err(format!("case {} structural expectation mismatch", c.id));
    }
    Ok(m)
}
struct Utility {
    stack: u64,
    numerator: i128,
    reduced_num: i128,
    reduced_den: u64,
    chips: f64,
    bb: f64,
}
struct Report {
    c: Case,
    wins: u64,
    losses: u64,
    ties: u64,
    canonical_counts: (u64, u64, u64),
    numerators: (u64, u64),
    utilities: Vec<Utility>,
    applications: u64,
}
fn near(actual: f64, expected: f64) -> bool {
    actual.is_finite()
        && expected.is_finite()
        && (actual - expected).abs() <= 32.0 * f64::EPSILON * expected.abs().max(1.0)
}
fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}
fn validate(id: char, w: u64, l: u64, t: u64, n: u64) -> Result<Report, String> {
    let c = case(id)?;
    if n != 1_712_304 || w.checked_add(l).and_then(|x| x.checked_add(t)) != Some(n) {
        return Err("invalid complete W/L/T/N".into());
    }
    match id {
        'A' | 'B' if (w, l, t) != (730_541, 975_909, 5854) => {
            return Err("historical/suit count mismatch".into());
        }
        'C' if (w, l, t) != (975_909, 730_541, 5854) => {
            return Err("reversal count mismatch".into());
        }
        'F' if w != l => return Err("self-reversal count mismatch".into()),
        _ => (),
    }
    let m = mapping(c)?;
    let canonical_w = if c.exchanged { l } else { w };
    let counts = ExactOutcomeCounts::new(
        u32::try_from(canonical_w).map_err(|e| e.to_string())?,
        u32::try_from(t).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let record = CanonicalOutcomeRecord::new(&m, counts).map_err(|e| e.to_string())?;
    let requested = record.for_mapping(&m).map_err(|e| e.to_string())?;
    let restored = requested.counts();
    if (
        u64::from(restored.wins()),
        u64::from(restored.losses()),
        u64::from(restored.ties()),
        u64::from(restored.total()),
    ) != (w, l, t, n)
    {
        return Err("requested reconstruction mismatch".into());
    }
    let exact = requested.equity();
    let numerators = (2 * w + t, 2 * l + t);
    if (
        exact.sb_numerator(),
        exact.bb_numerator(),
        exact.denominator(),
    ) != (numerators.0, numerators.1, 2 * n)
        || numerators.0 + numerators.1 != 2 * n
    {
        return Err("exact equity mismatch".into());
    }
    let mut utilities = Vec::with_capacity(3);
    for stack in [500u64, 1000, 1500] {
        let config = GameConfig::new(SeatId::new(0), SeatId::new(1), stack, 50, 100)
            .map_err(|e| e.to_string())?;
        let u = requested
            .called_utility(&config)
            .map_err(|e| e.to_string())?;
        let numerator = i128::from(stack) * (i128::from(w) - i128::from(l));
        let factor = gcd(numerator.unsigned_abs(), u128::from(n));
        let reduced_num = numerator / factor as i128;
        let reduced_den = (u128::from(n) / factor) as u64;
        let independent = numerator as f64 / n as f64;
        if u.numerator() != numerator
            || u.denominator() != n
            || !near(u.sb_chips(), independent)
            || !near(u.bb_chips(), -independent)
            || !near(u.sb_big_blinds(), independent / 100.0)
            || !near(u.bb_big_blinds(), -independent / 100.0)
        {
            return Err("called utility mismatch".into());
        }
        if ['A', 'B', 'C'].contains(&id) {
            let expected = if id == 'C' { 1 } else { -1 } * i128::from(stack) * 15_335_500 / 1000;
            if numerator * 107_019 != expected * i128::from(n) {
                return Err("historical exact fraction mismatch".into());
            }
        }
        utilities.push(Utility {
            stack,
            numerator,
            reduced_num,
            reduced_den,
            chips: u.sb_chips(),
            bb: u.sb_big_blinds(),
        });
    }
    Ok(Report {
        c,
        wins: w,
        losses: l,
        ties: t,
        canonical_counts: (
            u64::from(counts.wins()),
            u64::from(counts.losses()),
            u64::from(counts.ties()),
        ),
        numerators,
        utilities,
        applications: 48,
    })
}
fn integer(text: &str) -> Result<u64, String> {
    if text.is_empty()
        || text.len() > 20
        || !text.bytes().all(|b| b.is_ascii_digit())
        || (text.len() > 1 && text.starts_with('0'))
    {
        return Err("noncanonical unsigned integer".into());
    }
    text.parse().map_err(|e| format!("integer: {e}"))
}
fn structure(c: Case) -> String {
    format!(
        "\"case\":\"{}\",\"canonical_tuple\":{:?},\"key\":{},\"orientation\":\"{}\",\"orbit\":{},\"self_reversing\":{}",
        c.id,
        c.tuple,
        c.key,
        if c.exchanged {
            "Exchanged"
        } else {
            "Preserved"
        },
        c.orbit,
        c.self_reversing
    )
}
fn render(r: &Report) -> String {
    let utilities=r.utilities.iter().map(|u|format!("{{\"stack\":{},\"sb_numerator\":{},\"bb_numerator\":{},\"denominator\":1712304,\"reduced_sb_numerator\":{},\"reduced_denominator\":{},\"sb_chips\":{},\"bb_chips\":{},\"sb_bb\":{},\"bb_bb\":{}}}",u.stack,u.numerator,-u.numerator,u.reduced_num,u.reduced_den,u.chips,-u.chips,u.bb,-u.bb)).collect::<Vec<_>>().join(",");
    format!(
        "{{{},\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":{},\"losses\":{},\"ties\":{},\"total\":1712304,\"canonical_wins\":{},\"canonical_losses\":{},\"canonical_ties\":{},\"sb_equity_numerator\":{},\"bb_equity_numerator\":{},\"equity_denominator\":3424608,\"utilities\":[{}],\"applications\":{},\"visits\":0,\"address_checks\":0}}\n",
        structure(r.c),
        r.wins,
        r.losses,
        r.ties,
        r.canonical_counts.0,
        r.canonical_counts.1,
        r.canonical_counts.2,
        r.numerators.0,
        r.numerators.1,
        utilities,
        r.applications
    )
}
fn run(args: &[String]) -> Result<String, String> {
    if args == ["--preflight"] {
        let mut rows = Vec::new();
        for id in 'A'..='F' {
            let c = case(id)?;
            mapping(c)?;
            rows.push(format!("{{{}}}", structure(c)));
        }
        return Ok(format!(
            "{{\"preflight\":true,\"cases\":[{}],\"applications\":288,\"visits\":0,\"address_checks\":0}}\n",
            rows.join(",")
        ));
    }
    if args.len() != 6 || args[0] != "--case" || args[1].len() != 1 {
        return Err("usage: --preflight | --case A..F W L T N".into());
    }
    let id = args[1].chars().next().ok_or("missing case")?;
    let report = validate(
        id,
        integer(&args[2])?,
        integer(&args[3])?,
        integer(&args[4])?,
        integer(&args[5])?,
    )?;
    Ok(render(&report))
}
fn main() -> ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(text) => match io::stdout().lock().write_all(text.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("validator output error: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("validator rejected supplied evidence: {e}");
            ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_fixed_arithmetic_fixtures_and_failures() {
        let mut total_applications = 0;
        for (id, w, l, t) in [
            ('A', 730_541, 975_909, 5854),
            ('B', 730_541, 975_909, 5854),
            ('C', 975_909, 730_541, 5854),
            ('D', 856_000, 856_000, 304),
            ('E', 856_000, 856_000, 304),
            ('F', 856_000, 856_000, 304),
        ] {
            let report = validate(id, w, l, t, 1_712_304).unwrap();
            total_applications += report.applications;
            assert_eq!((report.wins, report.losses, report.ties), (w, l, t));
            assert_eq!(report.numerators.0 + report.numerators.1, 3_424_608);
            let json = render(&report);
            assert!(json.contains("\"classification\":\"supplied_counts_arithmetic_only\""));
            assert!(json.contains("\"applications\":48,\"visits\":0,\"address_checks\":0"));
            if ['A', 'B', 'C'].contains(&id) {
                let sign = if id == 'C' { 1 } else { -1 };
                assert_eq!(report.canonical_counts, (975_909, 730_541, 5854));
                for (u, (num, den)) in report.utilities.iter().zip([
                    (7_667_750, 107_019),
                    (15_335_500, 107_019),
                    (7_667_750, 35_673),
                ]) {
                    assert_eq!((u.reduced_num, u.reduced_den), (sign * num, den));
                }
            } else {
                assert!(
                    report
                        .utilities
                        .iter()
                        .all(|u| u.numerator == 0 && u.chips == 0.0)
                );
            }
        }
        // Invalid counts reject before constructing another mapping.
        for counts in [
            (0, 0, 0, 1_712_304),
            (u64::MAX, 1, 0, 1_712_304),
            (0, 0, 1_712_304, 0),
        ] {
            assert!(validate('A', counts.0, counts.1, counts.2, counts.3).is_err());
        }
        assert!(case('G').is_err());
        for token in ["-1", "1.0", "1e3", "01", "", "18446744073709551616"] {
            assert!(integer(token).is_err());
        }
        assert_eq!(integer("0").unwrap(), 0);
        for args in [
            vec![],
            vec!["--case", "AA", "0", "0", "1712304", "1712304"],
            vec!["--case", "G", "0", "0", "1712304", "1712304"],
            vec!["--case", "A", "-1", "0", "1712304", "1712304"],
        ] {
            assert!(run(&args.into_iter().map(str::to_owned).collect::<Vec<_>>()).is_err());
        }
        assert_eq!(total_applications, 288);
        println!(
            "P24_FIXTURE_WORK mappings=6 applications=288 visits=0 address_checks=0 utilities=18 synthetic_D_E_F=true"
        );
    }
}
