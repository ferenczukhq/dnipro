# Dnipro

[![CI](https://github.com/ferenczukhq/dnipro/actions/workflows/ci.yml/badge.svg?branch=main&event=push)](https://github.com/ferenczukhq/dnipro/actions/workflows/ci.yml?query=branch%3Amain+event%3Apush)

**Open-source money-movement flows, specified before they are built.**

Dnipro runs the flows that move money: collect, split, hold, pay out and confirm. Each step is durable, retried safely and recorded in the ledger. Flows are described in plain language by the people who operate them, and nothing runs until a person approves it. This repository holds the design specification: seven primitives.

| | |
|---|---|
| **Status** | Draft specification, version 0.1 (December 2026) |
| **Implementation** | Skeleton. A placeholder state machine runs on czuk-log, the platform's replicated log, exercised by integration tests in CI. No money-movement functionality yet; product implementation will begin once Ferenczuk's U.S. practice is operating. |
| **Maintainer** | Ferenczuk LLC · [ferenczuk.com](https://ferenczuk.com/open-source/dnipro/) · contact@ferenczuk.com |
| **Related** | [Volhynia](https://github.com/ferenczukhq/volhynia) (ledger) · [Galicia](https://github.com/ferenczukhq/galicia) (reconciliation) |

## How a flow works

| | Stage | |
|---|---|---|
| 01 | **Define** | Describe the flow in plain words; a person approves the drafted steps |
| 02 | **Trigger** | An event or a call starts it |
| 03 | **Run** | Each step runs durably, for seconds or months |
| 04 | **Move** | Money moves, and the ledger records it |

## The specification

| ID | Primitive | File |
|---|---|---|
| DNP-1 | Flows from a prompt | [spec/01-flows-from-a-prompt.md](spec/01-flows-from-a-prompt.md) |
| DNP-2 | Any endpoint | [spec/02-any-endpoint.md](spec/02-any-endpoint.md) |
| DNP-3 | Durable runs | [spec/03-durable-runs.md](spec/03-durable-runs.md) |
| DNP-4 | Retries and idempotency | [spec/04-retries-and-idempotency.md](spec/04-retries-and-idempotency.md) |
| DNP-5 | Event-driven | [spec/05-event-driven.md](spec/05-event-driven.md) |
| DNP-6 | Inspectable runs | [spec/06-inspectable-runs.md](spec/06-inspectable-runs.md) |
| DNP-7 | Event triggers | [spec/07-event-triggers.md](spec/07-event-triggers.md) |

Start with [spec/00-conventions.md](spec/00-conventions.md). Definitions are collected in [GLOSSARY.md](GLOSSARY.md).

## Human approval

Dnipro uses natural-language drafting so that analysts and operators, not only engineers, can define how money moves. Drafting never executes anything. Every flow definition and every trigger requires explicit approval by an authorized person before it can run, and every approval is recorded.

## Code

The Rust crate in this repository is a skeleton with no money-movement functionality. It holds [`Skeleton`](src/lib.rs), a placeholder state machine that counts the commands it receives, and [integration tests](tests/czuk_log.rs) that run it on the in-memory reference implementation of [czuk-log](https://github.com/ferenczukhq/platform/tree/main/crates/czuk-log), the replicated log of the [Ferenczuk platform](https://github.com/ferenczukhq/platform). The platform is pinned to a specific commit in [`Cargo.toml`](Cargo.toml), so each platform update reaches Dnipro as a deliberate change checked by CI.

Requires Rust 1.88 or later.

```sh
cargo test
```

Continuous integration checks formatting, Clippy lints, tests, documentation, the minimum supported Rust version and, with [cargo-deny](https://github.com/EmbarkStudios/cargo-deny), dependency licenses, security advisories and sources.

## Contributing

Comments are welcome as GitHub issues referencing the requirement identifier (for example, `DNP-4.2`). See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Apache License 2.0. See [LICENSE](LICENSE).
