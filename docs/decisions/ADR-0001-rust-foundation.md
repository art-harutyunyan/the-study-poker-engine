# ADR-0001 — Rust Foundation

Status: Accepted
Date: 2026-12-03
Decision owner: Product owner
Authorization: Explicit PE0-B Task 1 and resume instructions in this session.

## Context

PE0-D selected a minimal offline Rust foundation. The product owner authorized
one root library crate, edition 2024, standard-library-only PE0-B/PE1 work, and
an exact Rust 1.100.1 pin. The existing stable MSVC installation reports that
version; the separately selectable `1.100.1-x86_64-pc-windows-msvc` toolchain
was installed through official Rustup under the explicit resume authorization.

## Options considered

- One root library crate: smallest build and review surface for the first phases.
- Multiple crates or an immediate CLI: defer until measured needs justify them.
- Moving `stable` alias: unsuitable for repeatable verification; use an exact pin.

## Decision

- Root package `study-poker-engine`, library `study_poker_engine`, version `0.1.0`,
  edition 2024, `publish = false`.
- Pin Rust `1.100.1` in `rust-toolchain.toml` with the minimal profile and explicit
  `rustfmt` and `clippy` components. It supports edition 2024 and was verified
  locally with compiler commit `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`.
- Use the standard library only in PE0-B and PE1. Add no external crates, binary,
  CLI, service, database, or poker logic in Task 1.
- Generate and retain `Cargo.lock` in version control; all verification uses
  `--locked` where supported. Ignore `/target/` while keeping the lockfile trackable.
- Use deterministic tests and repeatable commands; introduce no random or
  environment-dependent smoke-test behavior.
- Keep the toolchain pin portable: `channel = "1.100.1"` selects the native host
  toolchain. This machine uses `x86_64-pc-windows-msvc`; Linux verification uses
  its native host with the same release.

## Consequences

The project has a minimal library foundation without a public API. Updating the
compiler pin requires an intentional, reviewed change. The pin and lockfile
stabilize tool and dependency selection; they do not establish byte-identical
artifacts across operating systems.

Only ADR-0001 is accepted here. ADR-0002 and ADR-0005 retain their existing
approval gates. This authorization covers Task 1 only.

## Validation / follow-up

Run `cargo test --locked`, `cargo fmt --all -- --check`,
`cargo clippy --all-targets --locked -- -D warnings`, and
`cargo check --all-targets --locked` on Windows. Task 2 must establish Windows
and Linux GitHub Actions verification and developer instructions after separate
authorization. Local success is not CI or Linux evidence.

## References

- [Architecture](../architecture/technical-architecture.md)
- [PE0-B bootstrap plan](../plans/pe0-b-bootstrap-plan.md)
- [Task 1 evidence](../reviews/pe0-b-task1-evidence.md)
