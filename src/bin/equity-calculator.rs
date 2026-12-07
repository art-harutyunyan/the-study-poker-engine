use std::io::{self, Write};
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};
use study_poker_engine::cards::Card;
use study_poker_engine::combos::Combo;
use study_poker_engine::equity::{EquityControl, EquityError, exact_equity};

const HELP: &str = "The Study - Preflop Equity Calculator

Usage: equity-calculator [--json] P1_CARD1 P1_CARD2 P2_CARD1 P2_CARD2
       equity-calculator --help

Example: cargo run --release --bin equity-calculator -- As Kh Qc Qd
         cargo run --release --bin equity-calculator -- --json As Kh Qc Qd

Enter four exact cards: uppercase ranks 2..9,T,J,Q,K,A and lowercase suits c,d,h,s.
Abstract hand categories (87o, K2s, AA, AKs) are unsupported; specify exact suits.
--json writes one developer JSON object; --help must be used alone.

One exact preflop heads-up matchup per release-mode invocation, with no retry.
Win/loss/tie probabilities are separate from equity, which includes half ties.
The 115-second deadline is cooperative, not a guaranteed wall-clock kill.
No external memory/output caps or interactive cancellation handler are provided.
Ordinary process termination remains available. No ranges, batches or strategy EV.
";

#[derive(Debug)]
struct Request {
    cards: [Card; 4],
    hero: Combo,
    opponent: Combo,
    json: bool,
}

#[derive(Debug)]
enum Invocation {
    Help,
    Calculate(Request),
}

fn parse_args(args: &[String]) -> Result<Invocation, String> {
    if args == ["--help"] {
        return Ok(Invocation::Help);
    }
    let mut json = false;
    let mut tokens = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--json" if !json => json = true,
            "--json" => return Err("repeated option --json".into()),
            "--help" => return Err("--help must be used alone".into()),
            option if option.starts_with('-') => {
                return Err(format!("unknown option {option:?}"));
            }
            _ => tokens.push(arg),
        }
    }
    if tokens.len() != 4 {
        return Err(
            "expected exactly four exact-card tokens: P1_CARD1 P1_CARD2 P2_CARD1 P2_CARD2".into(),
        );
    }
    let mut cards = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        cards.push(Card::parse(token).map_err(|error| {
            format!(
                "card {} {token:?}: {error}; use exact cards such as As Kh, not hand categories",
                index + 1
            )
        })?);
    }
    let cards = [cards[0], cards[1], cards[2], cards[3]];
    let hero = Combo::new(cards[0], cards[1]).map_err(|e| format!("Player 1: {e}"))?;
    let opponent = Combo::new(cards[2], cards[3]).map_err(|e| format!("Player 2: {e}"))?;
    if !hero.compatible(opponent) {
        return Err("shared cards across Player 1 and Player 2".into());
    }
    Ok(Invocation::Calculate(Request {
        cards,
        hero,
        opponent,
        json,
    }))
}

// Private presentation data; production values will come only from EquityResult.
struct Report {
    wins: u64,
    losses: u64,
    ties: u64,
    total: u64,
    hero_equity: f64,
    opponent_equity: f64,
    elapsed: Duration,
}

fn run(
    args: &[String],
    release: bool,
    calculate: impl FnOnce(Combo, Combo) -> Result<Report, EquityError>,
) -> Result<String, String> {
    let request = match parse_args(args)? {
        Invocation::Help => return Ok(HELP.into()),
        Invocation::Calculate(request) => request,
    };
    if !release {
        return Err("genuine calculations require --release: cargo run --release --bin equity-calculator -- <four exact cards>".into());
    }
    let report = calculate(request.hero, request.opponent)
        .map_err(|error| format!("calculation failed: {error}"))?;
    Ok(format_report(&request, &report))
}

fn calculate(hero: Combo, opponent: Combo) -> Result<Report, EquityError> {
    // Retain the engine cancellation interface; no interactive signal handler.
    let cancelled = AtomicBool::new(false);
    let control = EquityControl::new(&cancelled, Instant::now() + Duration::from_secs(115));
    let started = Instant::now();
    let result = exact_equity(hero, opponent, &control)?;
    let elapsed = started.elapsed();
    Ok(Report {
        wins: result.wins(),
        losses: result.losses(),
        ties: result.ties(),
        total: result.total_boards(),
        hero_equity: result.hero_equity(),
        opponent_equity: result.villain_equity(),
        elapsed,
    })
}

fn format_report(request: &Request, report: &Report) -> String {
    let [a, b, c, d] = request.cards;
    let win = report.wins as f64 / report.total as f64 * 100.0;
    let loss = report.losses as f64 / report.total as f64 * 100.0;
    let tie = report.ties as f64 / report.total as f64 * 100.0;
    let hero_equity = report.hero_equity * 100.0;
    let opponent_equity = report.opponent_equity * 100.0;
    let ms = report.elapsed.as_secs_f64() * 1000.0;
    if request.json {
        // Card Display emits only validated ASCII rank/suit tokens. All numeric
        // values come from a complete EquityResult and a finite Duration, so no
        // user text, escaping-sensitive strings, NaN or infinity can enter JSON.
        format!(
            concat!(
                "{{\"method\":\"exact_preflop_heads_up_enumeration\",",
                "\"player1\":{{\"cards\":[\"{a}\",\"{b}\"],\"wins\":{wins},\"losses\":{losses},\"ties\":{ties},",
                "\"win_percent\":{win},\"loss_percent\":{loss},\"tie_percent\":{tie},\"equity_percent\":{hero_equity}}},",
                "\"player2\":{{\"cards\":[\"{c}\",\"{d}\"],\"wins\":{losses},\"losses\":{wins},\"ties\":{ties},",
                "\"win_percent\":{loss},\"loss_percent\":{win},\"tie_percent\":{tie},\"equity_percent\":{opponent_equity}}},",
                "\"total_boards\":{total},\"calculation_ms\":{ms}}}\n"
            ),
            wins = report.wins,
            losses = report.losses,
            ties = report.ties,
            total = report.total,
            a = a,
            b = b,
            c = c,
            d = d,
            win = win,
            loss = loss,
            tie = tie,
            hero_equity = hero_equity,
            opponent_equity = opponent_equity,
            ms = ms,
        )
    } else {
        format!(
            "The Study - Preflop Equity Calculator\n\n\
             Player 1: {a} {b}\nPlayer 2: {c} {d}\n\n\
             {label:<14}{p1:>14}{p2:>14}\n\
             {win_label:<14}{win:>13.4}%{loss:>13.4}%\n\
             {loss_label:<14}{loss:>13.4}%{win:>13.4}%\n\
             {tie_label:<14}{tie:>13.4}%{tie:>13.4}%\n\
             {equity_label:<14}{hero_equity:>13.4}%{opponent_equity:>13.4}%\n\n\
             Exact outcome counts:\nPlayer 1 wins: {wins}\nPlayer 2 wins: {losses}\n\
             Ties: {ties}\nTotal boards: {total}\n\n\
             Method: Exact preflop heads-up enumeration\nCalculation time: {ms:.3} ms\n",
            label = "",
            p1 = "Player 1",
            p2 = "Player 2",
            win_label = "Win",
            loss_label = "Loss",
            tie_label = "Tie",
            equity_label = "Equity",
            wins = report.wins,
            losses = report.losses,
            ties = report.ties,
            total = report.total,
        )
    }
}

fn main() -> ExitCode {
    let result = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| "arguments must be valid Unicode exact-card tokens".to_string())
        })
        .collect::<Result<Vec<_>, _>>()
        .and_then(|args| run(&args, !cfg!(debug_assertions), calculate));
    match result {
        Ok(output) => match io::stdout().lock().write_all(output.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: cannot write output: {error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("error: {error}\nUse --help for usage.");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[path = "equity-calculator/tests.rs"]
mod tests;
