# PE0-B Task 2 — CI and Developer Context Evidence

Date: 2026-12-03
Status: Local verification passed; independent review and remote CI status below.

## Repository and scope

- Repository: `art-harutyunyan/the-study-poker-engine`
- Root: `C:/Arthur/Repos/Poker/the-study-poker-engine`
- Branch: `feature/pe0-b-bootstrap`
- Base/current HEAD: `90240d8315abd32905e3813557955a4ac557cace`
  (`PE0-B Task 1 - ready for review`). No new commit was created by this task.
- [PR #2](https://github.com/art-harutyunyan/the-study-poker-engine/pull/2)
  is open against `main`; its head matches the base above. `main` includes the
  PE0-D merge at `1c8fe3a918d12323cf138d7c6c69982338d9680a`.
- Initial working tree was clean, with no root README, repository `AGENTS.md`,
  or workflow to overwrite. Supplied global instructions applied. The new
  `AGENTS.md` was checked against those instructions and the existing design.
- The relevant PRD, architecture, roadmap, PE0-B/PE1 plans, accepted ADR-0001,
  Task 1 evidence, and Cargo foundation were inspected; unchanged design context
  from this task chain was reused. Task 1 was not recreated.

Exactly four repository files were created:

1. [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml)
2. [`README.md`](../../README.md)
3. [`AGENTS.md`](../../AGENTS.md)
4. `docs/reviews/pe0-b-task2-evidence.md` (this record)

## Workflow design

The workflow triggers on pull requests targeting `main` (including updates to
an open PR) and pushes to `main`. Permissions are limited to `contents: read`.
One job definition has only the required OS dimension: `windows-latest` and
`ubuntu-latest`. `fail-fast: false` lets both OS checks report their outcome.
There are no caches, artifact uploads, extra jobs, secrets, or paid services.

Both hosted runner families use PowerShell Core (`pwsh`). After checkout, the
workflow provisions official Rust `1.100.1` with Rustup, the minimal profile,
rustfmt and Clippy. The host is selected natively; Windows uses MSVC. It then
prints verbose compiler and Cargo versions and fails unless they are exactly
1.100.1. It uses the repository's toolchain override for all Cargo checks.

Each required Cargo command runs in its own step, with no `continue-on-error`
or skipping condition. GitHub's PowerShell runner propagates the final native
command exit code; the multiline version guard explicitly propagates failed
version commands and throws on a version mismatch.

## Action and dependency provenance

The only external action is GitHub-maintained `actions/checkout`:

- Upstream release: [v7.0.1](https://github.com/actions/checkout/releases/tag/v7.0.1).
- Immutable commit pin: `3d3c42e5aac5ba805825da76410c181273ba90b1`.
- The GitHub tag-ref API resolved v7.0.1 directly to that commit. At the pinned
  commit, [action.yml](https://github.com/actions/checkout/blob/3d3c42e5aac5ba805825da76410c181273ba90b1/action.yml)
  declares the `node24` runtime and supports `persist-credentials`; this workflow
  sets that input to false. The upstream
  [package.json](https://github.com/actions/checkout/blob/3d3c42e5aac5ba805825da76410c181273ba90b1/package.json)
  identifies GitHub, version 7.0.1 and the MIT license. The release, tag mapping,
  action inputs/runtime and package metadata were reviewed; this is not a full
  audit of the action's bundled JavaScript dependencies.
- Rust provisioning uses the hosted runner's Rustup directly, with no additional
  toolchain action or moving `stable`/nightly release selection.
- Cargo metadata still reports one local library package and an empty dependency
  list. No Cargo dependencies or package configuration changed.

Workflow conventions were checked against
[GitHub's workflow syntax documentation](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax),
including branch filters, the OS matrix and cross-platform `pwsh` shell.

## Developer and agent instructions

The root README records the offline research purpose and application boundary,
exact toolchain setup, Windows MSVC/SDK and Linux compiler/header prerequisites,
build and four verification commands, design links, and review/authorization
rules. It labels remote CI as pending rather than claiming successful runs.

The repository `AGENTS.md` is 350 whitespace-delimited words. It covers product
ownership, source documents, proposals versus Accepted ADRs, bounded tasks,
deterministic independently verified mathematics, focused tests, preservation
of user work, cross-repository contract inspection, and authorization limits.
It neither approves another ADR nor authorizes PE1 or automatic A3 promotion.

## Local verification

All commands ran from the repository root on Windows. Rustup selected
`1.100.1-x86_64-pc-windows-msvc` through `rust-toolchain.toml`:

```text
rustc 1.100.1 (20ddd0171 2026-11-25)
host: x86_64-pc-windows-msvc
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

| Check | Exit code | Observed result |
|---|---:|---|
| Workflow's compiler/Cargo version guard, executed locally | 0 | Both exact version assertions passed |
| `cargo test --locked` | 0 | 1 smoke test passed, 0 failed; 0 doctests |
| `cargo fmt --all -- --check` | 0 | No formatting differences |
| `cargo clippy --all-targets --locked -- -D warnings` | 0 | No warnings |
| `cargo check --all-targets --locked` | 0 | All targets checked |
| `cargo metadata --locked --offline --format-version 1` | 0 | Root library only, no external dependencies |
| `rustup show active-toolchain` | 0 | Exact 1.100.1 MSVC project override |
| Node YAML parsing and targeted configuration validation | 0 | Trigger, permission, OS matrix, action pin, provisioning and check-step assertions passed |

YAML parsing used existing `js-yaml` 4.3.2 available in the sibling application's
installed tooling, read only. No parser or other dependency was installed,
copied into this repository, or added to the workflow. Validation checked the
parsed mapping and rejected any deviation from the intended required commands,
checked that those commands appear in the README, and counted the agent file.
This validates YAML syntax and the targeted configuration; GitHub's complete
workflow schema and hosted runtime remain a remote verification gate.

## Windows concerns and known limitations

The terminal's inherited PATH was refreshed only for the verification process
by prepending `C:\Users\Lenovo\.cargo\bin`. Rustup/Cargo ran with approved access
to the existing owner profile outside the sandbox. No software, system settings
or Visual Studio components were installed in Task 2.

The version guard was extracted from the parsed YAML and executed by local
Windows PowerShell. It uses syntax shared with the hosted `pwsh` shell, but
this is not a local execution of the complete GitHub runner. Hosted images
must supply Rustup, PowerShell Core and the platform build prerequisites.
The pinned checkout action needs a runner capable of Node 24; the selected
GitHub-hosted runner families are intended for that runtime.

Git under the sandbox account warns that the owner's global ignore file cannot
be read; per-command `safe.directory` is used without changing global settings.
Repository-local ignore rules still exclude `/target/`.

## Independent review and final repository checks

A separate reviewer inspected the four new files, branch, HEAD and Git scope.
Critical findings: none. Important findings: none. One Minor report suggested
that the documented Windows paths contained doubled backslashes. Checking the
actual characters found no consecutive backslashes: the README path contains
two separators and the full evidence path four. The apparent duplication came
from escaped tool output; no path edit was necessary. No findings remain
unresolved. The reviewer did not rerun Cargo, execute hosted CI, independently
resolve the upstream action pin, or inspect sibling tooling.

Final checks: `git diff --check` exited 0, and separate whitespace checks covered
the new untracked files. All 19 added relative Markdown links resolve. The
README's four verification commands match the parsed workflow. `AGENTS.md`
contains 350 words and preserves the existing global instructions and phase gates.
An explicit diff against the base commit confirmed the Task 1 Cargo foundation,
ADRs and existing specifications/plans are unchanged. Git reports only the four
new files above, all untracked, with nothing staged. `git diff --stat` is empty
because it excludes untracked files. No build artifacts appear in that status.

## Remote CI and PE0-B acceptance

**Remote Windows CI: PENDING. Remote Ubuntu/Linux CI: PENDING.** The workflow
exists locally and has not been committed or pushed by this task. Local Windows
checks are not evidence of a hosted Windows or Ubuntu run.

PE0-B is ready for final source review with local verification and independent
review complete. Full acceptance and merge approval remain conditional on observed
successful Windows and Ubuntu jobs in PR #2 and product-owner acceptance.
PE1 remains unstarted and requires its own phase authorization.

To finish verification, the owner or an explicitly authorized agent must:

1. Commit these four files on `feature/pe0-b-bootstrap` and push that branch to
   update the existing PR #2. Do not open a replacement PR.
2. In PR #2's Checks tab, inspect `Verify (windows-latest)` and
   `Verify (ubuntu-latest)` for the new commit. Confirm exact Rust/Cargo 1.100.1,
   component provisioning and all four required checks in each job's logs.
3. Record the commit SHA, run URL, per-OS results and any fixes before asking
   for final PE0-B merge approval. A push to `main` will verify the merged state.

No commit, push, merge, deployment, application change or poker logic is part
of this task's execution.
