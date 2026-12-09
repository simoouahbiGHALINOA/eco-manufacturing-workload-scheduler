# eco-manufacturing-workload-scheduler

A deterministic production-line scheduler for finite work-center shifts.

## Features

- Schedules active jobs in earliest-due-date, priority, then job-ID order.
- Assigns each job to its earliest-available eligible active center, with stable center-ID tie-breaking.
- Prevents shift overrun and reports work that cannot fit as deferred.
- Reports completion time and minutes late without changing source jobs or centers.
- Validates IDs, durations, shift windows, and center references before planning.

All time values are caller-provided minutes on one shared timeline; the library does not use a clock or external system.

## Run

```powershell
cargo run
```

## Validate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

## Architecture

See [docs/architecture.md](docs/architecture.md) for scheduling and constraint semantics. A tailored project overview is available at [docs/index.html](docs/index.html).

The standard-library Rust core is deterministic and side-effect free. GitHub Actions validates formatting, lint, tests, and build. A separate Pages workflow can deploy the static `docs/` site when run by the repository owner.
