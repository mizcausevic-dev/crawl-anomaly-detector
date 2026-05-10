use crate::model::{Anomaly, CanonicalState, CrawlRecord, DetectionReport, Indexability};

pub fn analyze(records: &[CrawlRecord]) -> DetectionReport {
    let average_response_ms = average_response(records);
    let error_pages = records
        .iter()
        .filter(|record| record.status_code >= 400)
        .count();

    let mut anomalies = Vec::new();

    if let Some(anomaly) = error_surge(records) {
        anomalies.push(anomaly);
    }

    if let Some(anomaly) = latency_spike(records, average_response_ms) {
        anomalies.push(anomaly);
    }

    if let Some(anomaly) = canonical_drift(records) {
        anomalies.push(anomaly);
    }

    if let Some(anomaly) = visibility_drop(records) {
        anomalies.push(anomaly);
    }

    let anomaly_score = anomalies.iter().map(|item| item.score as u32).max().unwrap_or(18) as u8;

    DetectionReport {
        records: records.len(),
        error_pages,
        average_response_ms,
        anomaly_score,
        anomalies,
    }
}

fn average_response(records: &[CrawlRecord]) -> u32 {
    if records.is_empty() {
        return 0;
    }

    let total = records.iter().map(|record| record.response_ms as u64).sum::<u64>();
    (total / records.len() as u64) as u32
}

fn error_surge(records: &[CrawlRecord]) -> Option<Anomaly> {
    let affected = records
        .iter()
        .filter(|record| record.status_code >= 400)
        .map(|record| format!("{} {} {}", record.status_code, record.url, record.timestamp))
        .collect::<Vec<_>>();

    if affected.len() < 3 {
        return None;
    }

    Some(Anomaly {
        code: "error_surge",
        severity: "high",
        score: 87,
        summary: "Crawler-facing error volume suggests a real indexing disruption instead of a one-off miss.".to_string(),
        evidence: affected,
        recommended_next_action: "Stabilize failing routes, verify origin health, and recheck crawl behavior after the next fetch window.".to_string(),
    })
}

fn latency_spike(records: &[CrawlRecord], average_response_ms: u32) -> Option<Anomaly> {
    let threshold = average_response_ms.saturating_mul(3) / 2;
    let affected = records
        .iter()
        .filter(|record| record.response_ms > threshold && record.response_ms > 900)
        .map(|record| format!("{}ms {} {}", record.response_ms, record.url, record.timestamp))
        .collect::<Vec<_>>();

    if affected.len() < 2 {
        return None;
    }

    Some(Anomaly {
        code: "latency_spike",
        severity: "moderate",
        score: 74,
        summary: "Response times are elevated enough to degrade crawl efficiency on critical surfaces.".to_string(),
        evidence: affected,
        recommended_next_action: "Profile slow routes, inspect cache posture, and prioritize recovery on high-value indexable pages.".to_string(),
    })
}

fn canonical_drift(records: &[CrawlRecord]) -> Option<Anomaly> {
    let affected = records
        .iter()
        .filter(|record| matches!(record.canonical_state, CanonicalState::Mismatch | CanonicalState::Missing))
        .map(|record| format!("canonical {:?} on {}", record.canonical_state, record.url))
        .collect::<Vec<_>>();

    if affected.is_empty() {
        return None;
    }

    Some(Anomaly {
        code: "canonical_drift",
        severity: "moderate",
        score: 68,
        summary: "Canonical state is drifting away from the intended URL authority path.".to_string(),
        evidence: affected,
        recommended_next_action: "Repair canonical targets and verify that redirected or duplicate surfaces do not compete for indexation.".to_string(),
    })
}

fn visibility_drop(records: &[CrawlRecord]) -> Option<Anomaly> {
    let affected = records
        .iter()
        .filter(|record| matches!(record.indexability, Indexability::Noindex) || record.change_pct <= -30)
        .map(|record| format!("{} visibility shift {}%", record.url, record.change_pct))
        .collect::<Vec<_>>();

    if affected.len() < 2 {
        return None;
    }

    Some(Anomaly {
        code: "visibility_drop",
        severity: "high",
        score: 82,
        summary: "Indexability and visibility patterns suggest a real crawl or governance regression.".to_string(),
        evidence: affected,
        recommended_next_action: "Audit noindex directives, recover affected launch pages, and confirm crawl access on pages with steep visibility loss.".to_string(),
    })
}
