use crate::model::{CanonicalState, CrawlRecord, Indexability};

pub fn parse_csv(input: &str) -> Result<Vec<CrawlRecord>, String> {
    let mut lines = input.lines();
    let header = lines.next().ok_or_else(|| "missing CSV header".to_string())?;

    if !header.contains("timestamp") || !header.contains("status_code") {
        return Err("unexpected CSV header".to_string());
    }

    let mut records = Vec::new();

    for (index, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }

        let parts = line.split(',').map(str::trim).collect::<Vec<_>>();
        if parts.len() != 10 {
            return Err(format!("line {} has {} columns; expected 10", index + 2, parts.len()));
        }

        records.push(CrawlRecord {
            timestamp: parts[0].to_string(),
            url: parts[1].to_string(),
            status_code: parts[2]
                .parse::<u16>()
                .map_err(|_| format!("invalid status_code on line {}", index + 2))?,
            user_agent_class: parts[3].to_string(),
            crawl_type: parts[4].to_string(),
            response_ms: parts[5]
                .parse::<u32>()
                .map_err(|_| format!("invalid response_ms on line {}", index + 2))?,
            canonical_state: CanonicalState::from_str(parts[6])?,
            indexability: Indexability::from_str(parts[7])?,
            depth: parts[8]
                .parse::<u8>()
                .map_err(|_| format!("invalid depth on line {}", index + 2))?,
            change_pct: parts[9]
                .parse::<i32>()
                .map_err(|_| format!("invalid change_pct on line {}", index + 2))?,
        });
    }

    Ok(records)
}
