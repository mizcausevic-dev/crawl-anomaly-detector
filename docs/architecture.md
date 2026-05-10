# Crawl Anomaly Detector Architecture

## Service Overview

Crawl Anomaly Detector models a search-observability tool for parsing crawl event datasets and translating them into operator-ready anomaly signals.

It is designed to represent the kind of utility search, platform, or web engineering teams use to identify:

- crawler-facing error surges
- response-time regressions
- canonical drift
- indexability and visibility risk

## Processing Flow

1. Crawl event data is loaded from CSV.
2. The parser normalizes each record into a typed Rust model.
3. The detector runs anomaly passes across the dataset.
4. The report emits anomaly scores, evidence, and next actions.

## Current Output Modes

- terminal summary
- machine-readable JSON

## Anomaly Families

### Error Surge

- repeated 4xx or 5xx outcomes on crawler traffic
- concentrated route failure patterns

### Latency Spike

- degraded response time on critical crawl paths
- crawl-efficiency and freshness risk

### Canonical Drift

- missing or mismatched canonical authority
- duplicate or diluted URL ownership risk

### Visibility Drop

- aggressive noindex posture
- sharp crawl-surface decline on important paths
