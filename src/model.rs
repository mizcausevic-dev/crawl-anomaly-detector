#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanonicalState {
    SelfCanonical,
    Mismatch,
    Missing,
}

impl CanonicalState {
    pub fn from_str(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "self" => Ok(Self::SelfCanonical),
            "mismatch" => Ok(Self::Mismatch),
            "missing" => Ok(Self::Missing),
            other => Err(format!("unknown canonical_state '{other}'")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Indexability {
    Indexable,
    Noindex,
}

impl Indexability {
    pub fn from_str(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "indexable" => Ok(Self::Indexable),
            "noindex" => Ok(Self::Noindex),
            other => Err(format!("unknown indexability '{other}'")),
        }
    }
}

#[derive(Clone, Debug)]
pub struct CrawlRecord {
    pub timestamp: String,
    pub url: String,
    pub status_code: u16,
    pub user_agent_class: String,
    pub crawl_type: String,
    pub response_ms: u32,
    pub canonical_state: CanonicalState,
    pub indexability: Indexability,
    pub depth: u8,
    pub change_pct: i32,
}

#[derive(Clone, Debug)]
pub struct Anomaly {
    pub code: &'static str,
    pub severity: &'static str,
    pub score: u8,
    pub summary: String,
    pub evidence: Vec<String>,
    pub recommended_next_action: String,
}

#[derive(Clone, Debug)]
pub struct DetectionReport {
    pub records: usize,
    pub error_pages: usize,
    pub average_response_ms: u32,
    pub anomaly_score: u8,
    pub anomalies: Vec<Anomaly>,
}

impl DetectionReport {
    pub fn to_json(&self) -> String {
        let anomalies = self
            .anomalies
            .iter()
            .map(|anomaly| {
                let evidence = anomaly
                    .evidence
                    .iter()
                    .map(|item| format!("\"{}\"", escape_json(item)))
                    .collect::<Vec<_>>()
                    .join(", ");

                format!(
                    "{{\"code\":\"{}\",\"severity\":\"{}\",\"score\":{},\"summary\":\"{}\",\"evidence\":[{}],\"recommendedNextAction\":\"{}\"}}",
                    anomaly.code,
                    anomaly.severity,
                    anomaly.score,
                    escape_json(&anomaly.summary),
                    evidence,
                    escape_json(&anomaly.recommended_next_action)
                )
            })
            .collect::<Vec<_>>()
            .join(", ");

        format!(
            "{{\"records\":{},\"errorPages\":{},\"averageResponseMs\":{},\"anomalyScore\":{},\"anomalies\":[{}]}}",
            self.records, self.error_pages, self.average_response_ms, self.anomaly_score, anomalies
        )
    }
}

fn escape_json(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}
