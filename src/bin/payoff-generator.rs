#[path = "../generation/mod.rs"]
mod generation;

fn main() -> std::process::ExitCode {
    match generation::run(std::env::args().skip(1).collect()) {
        Ok(message) => {
            println!("{message}");
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}
