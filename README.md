# The Study Poker Engine

An offline Rust research engine for poker mathematics and independently verified
strategy research. PE0-B currently contains only the library foundation, a smoke
test, and development infrastructure; poker logic belongs to later approved phases.

The separate **PokerCoachApp** application owns GG hand-history parsing,
observed hand reconstruction, A1 decision extraction, A2 strategy contracts,
A3 source matching, and future A4 grading/A5 Replayer integration. The engine
will produce research artifacts for separate review and approval. The application
will consume frozen, approved references without a live solver dependency.

## Developer setup

Use **Rust 1.100.1**, edition 2024, with Cargo, rustfmt, and Clippy. The repository's
`rust-toolchain.toml` selects the exact release; the moving `stable` alias is not
the project pin. PE0-B and PE1 use the standard library only.

- **Windows x64:** install official Rustup using the
  [Rust installation instructions](https://rust-lang.org/tools/install/).
  The MSVC target needs Visual Studio C++ x64/x86 Build Tools and a Windows SDK;
  see the [official MSVC prerequisites](https://rust-lang.github.io/rustup/installation/windows-msvc.html).
  Existing compatible Build Tools can be used; this project was verified locally
  with Build Tools 2019. Reopen PowerShell/VS Code after installation if Rust is
  absent from PATH; user Rust binaries normally live in `%USERPROFILE%\.cargo\bin`.
- **Linux:** install official Rustup from the same instructions, plus a system
  C compiler/linker and libc development headers (for example Ubuntu's
  `build-essential` package). Git is needed to clone the repository.

From the repository root, provision and inspect the exact native-host toolchain:

```text
rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy
rustup show active-toolchain
rustc -Vv
cargo -V
```

Confirm release `1.100.1`; Windows should report host `x86_64-pc-windows-msvc`.
Build with `cargo build --locked`. Before requesting review, run:

```text
cargo test --locked
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
```

Keep `Cargo.lock` in version control and `/target/` out of Git. The
[CI workflow](.github/workflows/ci.yml) runs these same four checks on
`windows-latest` and `ubuntu-latest` for pull requests targeting `main` and
pushes to `main`. It installs the exact compiler and rejects mismatched compiler
or Cargo versions. Remote results remain pending until the workflow runs on
GitHub; see the [Task 2 evidence](docs/reviews/pe0-b-task2-evidence.md).

## Design and contributions

Start with the [PRD](docs/PRD/poker-engine-prd.md),
[architecture](docs/architecture/technical-architecture.md),
[mathematics](docs/specifications/mathematical-specification.md), and
[roadmap](docs/plans/implementation-roadmap.md). The
[ADR index](docs/decisions/README.md) distinguishes accepted decisions from
proposals; [ADR-0001](docs/decisions/ADR-0001-rust-foundation.md) records the
accepted foundation. [AGENTS.md](AGENTS.md) provides concise project guidance.

Contribute one authorized task at a time: read its phase plan, add focused tests
for new behavior, make the smallest change, run the required checks, and submit
the diff and actual evidence for independent review and owner acceptance. Poker
mathematics requires independent verification. A research result is not an
approved A3 source, and a HU model does not establish 8-max tournament advice.
Commit, push, merge, deployment, and later phase work require authorization.
