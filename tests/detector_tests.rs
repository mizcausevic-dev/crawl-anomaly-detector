use crawl_anomaly_detector::{detector, parser};

const SAMPLE: &str = include_str!("../data/sample-crawl.csv");

#[test]
fn parser_reads_sample_data() {
    let records = parser::parse_csv(SAMPLE).expect("sample CSV should parse");
    assert_eq!(records.len(), 12);
    assert_eq!(records[0].url, "/platform");
}

#[test]
fn detector_finds_multiple_anomalies() {
    let records = parser::parse_csv(SAMPLE).expect("sample CSV should parse");
    let report = detector::analyze(&records);

    assert!(report.anomaly_score >= 80);
    assert!(report.anomalies.iter().any(|item| item.code == "error_surge"));
    assert!(report.anomalies.iter().any(|item| item.code == "canonical_drift"));
}
