# Crawl Anomaly Detector

> **Rust search observability portfolio project** demonstrating crawl log parsing, anomaly detection, indexing risk scoring, and operator-facing reporting for technical SEO and platform teams.

**Portfolio takeaway:** *"Search observability gets much stronger when crawl instability is translated into clear operational evidence instead of buried in raw logs."*

---

## Project Overview

| Attribute | Detail |
|---|---|
| **Language** | Rust |
| **Runtime Shape** | CLI |
| **Domain** | Crawl anomaly detection and search observability |
| **Anomaly Families** | error surge · latency spike · canonical drift · visibility drop |
| **Output Modes** | terminal summary · JSON |
| **Primary Users** | SEO engineering · web platform · search observability |

---

## Executive Summary

Crawl Anomaly Detector models the kind of utility technical SEO and platform teams use when crawler-facing instability needs to be turned into something operationally actionable. Instead of leaving crawl-event data as raw CSV or log exhaust, the project parses crawl records into typed Rust structures, runs anomaly passes across the dataset, and returns evidence-backed findings with severity, scores, and next actions.

The repo is intentionally built as a performance-minded Rust artifact rather than another web dashboard. It demonstrates how search observability can be treated as a systems problem: detect regressions, isolate signals, and surface the issues that actually change indexing or crawl efficiency outcomes.

---

## Detection Flow

```text
CSV crawl events
    |
    v
typed record parsing
    |
    +--> error surge analysis
    +--> latency spike analysis
    +--> canonical drift analysis
    +--> visibility drop analysis
    |
    v
severity-scored anomaly report
```

---

## Detection Model

### Error Surge

- repeated crawler-facing 4xx or 5xx responses
- route-level instability on important surfaces

### Latency Spike

- response-time inflation on crawled pages
- crawl-efficiency drag on key sections

### Canonical Drift

- missing canonical authority
- mismatched canonical ownership

### Visibility Drop

- aggressive noindex posture
- steep crawl-surface decline on valuable pages

---

## Usage

### Prerequisites

- Rust toolchain with `cargo`

### Run With Sample Data

```bash
cargo run
```

### Run With Custom Data

```bash
cargo run -- --input data/sample-crawl.csv
```

### JSON Output

```bash
cargo run -- --format json
```

### Tests

```bash
cargo test
```

---

## Sample Output

```text
Crawl Anomaly Detector
======================
Input: data/sample-crawl.csv
Records analyzed: 12
Average response: 510ms
Crawler-facing errors: 5
Overall anomaly score: 87

[HIGH] error_surge (score 87)
Summary: Crawler-facing error volume suggests a real indexing disruption instead of a one-off miss.
```

---

## Screenshots

### Hero Capture

![Hero](screenshots/01-hero.png)

### Terminal Analysis Surface

![Terminal analysis](screenshots/02-terminal-analysis.png)

### Anomaly Breakdown

![Anomaly breakdown](screenshots/03-anomaly-breakdown.png)

### Proof Layer

![Proof layer](screenshots/04-proof.png)

---

## Industry Applications

### Platform Migrations

- catch failing documentation and legacy route transitions before crawl quality erodes further
- isolate whether indexing damage is coming from redirects, 4xx drift, or canonical breakage

### Launch Readiness

- spot noindex drift and launch-surface instability while release teams still have time to react
- translate crawler regressions into concrete launch-blocking evidence

### Search Observability

- turn raw crawl exhaust into a compact operational signal for SEO engineering and platform teams
- rank the failure patterns most likely to distort indexation, freshness, or crawl efficiency

---

## What This Demonstrates

- Rust added meaningfully to the portfolio instead of as a token language checkbox
- typed parsing and anomaly scoring in a systems-oriented language
- search observability modeled as an operational detection problem
- CLI output shaped for real operator use
- evidence-backed reporting instead of vague analytics summaries

---

## Future Enhancements

- ingest ndjson or raw log formats in addition to CSV
- compare multiple crawl windows for drift detection
- add path clustering and template-level anomaly grouping
- export markdown briefings for search incident reviews
- expose the detector through a lightweight Rust service mode

---

## Tech Stack

[![Rust](https://img.shields.io/badge/Rust-1.95-1b120c?style=for-the-badge&logo=rust&logoColor=F3E8D7&labelColor=1b120c)](https://www.rust-lang.org/)
[![Cargo](https://img.shields.io/badge/Build-Cargo-2c2017?style=for-the-badge&logo=rust&logoColor=F7EAD8&labelColor=2c2017)](https://doc.rust-lang.org/cargo/)
[![Testing](https://img.shields.io/badge/Testing-cargo%20test-3b2a1f?style=for-the-badge&logo=rust&logoColor=F4E3CC&labelColor=3b2a1f)](https://doc.rust-lang.org/cargo/commands/cargo-test.html)
[![CI](https://img.shields.io/badge/CI-GitHub%20Actions-233449?style=for-the-badge&logo=githubactions&logoColor=9DE1FF&labelColor=233449)](https://github.com/features/actions)

### Portfolio Links

- [LinkedIn](https://www.linkedin.com/in/mirzacausevic)
- [Kinetic Gain](https://kineticgain.com/)
- [Skills Page](https://mizcausevic.com/skills/)
- [GitHub](https://github.com/mizcausevic-dev)

---

*Part of [mizcausevic-dev's GitHub portfolio](https://github.com/mizcausevic-dev), with a focus on search observability, technical SEO systems, and performance-minded infrastructure tooling.*
