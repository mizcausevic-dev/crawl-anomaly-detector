use std::{env, fs};

use crate::{detector, parser};

const SAMPLE_PATH: &str = "data/sample-crawl.csv";

pub fn run_from_env() -> Result<(), String> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let mut input_path = SAMPLE_PATH.to_string();
    let mut json_mode = false;

    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--input" => {
                let next = args
                    .get(index + 1)
                    .ok_or_else(|| "--input requires a file path".to_string())?;
                input_path = next.clone();
                index += 2;
            }
            "--format" => {
                let next = args
                    .get(index + 1)
                    .ok_or_else(|| "--format requires a value".to_string())?;
                if next == "json" {
                    json_mode = true;
                }
                index += 2;
            }
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            _ => {
                return Err(format!("unknown argument '{}'", args[index]));
            }
        }
    }

    let input = fs::read_to_string(&input_path)
        .map_err(|error| format!("failed to read '{}': {error}", input_path))?;
    let records = parser::parse_csv(&input)?;
    let report = detector::analyze(&records);

    if json_mode {
        println!("{}", report.to_json());
    } else {
        print_report(&input_path, &report);
    }

    Ok(())
}

fn print_help() {
    println!("crawl-anomaly-detector");
    println!("  --input <path>     CSV crawl data source");
    println!("  --format json      Emit machine-readable JSON");
}

fn print_report(input_path: &str, report: &crate::model::DetectionReport) {
    println!("Crawl Anomaly Detector");
    println!("======================");
    println!("Input: {input_path}");
    println!("Records analyzed: {}", report.records);
    println!("Average response: {}ms", report.average_response_ms);
    println!("Crawler-facing errors: {}", report.error_pages);
    println!("Overall anomaly score: {}", report.anomaly_score);
    println!();

    if report.anomalies.is_empty() {
        println!("No high-signal anomalies detected.");
        return;
    }

    for anomaly in &report.anomalies {
        println!(
            "[{}] {} (score {})",
            anomaly.severity.to_ascii_uppercase(),
            anomaly.code,
            anomaly.score
        );
        println!("Summary: {}", anomaly.summary);
        println!("Evidence:");
        for item in &anomaly.evidence {
            println!("  - {item}");
        }
        println!("Next action: {}", anomaly.recommended_next_action);
        println!();
    }
}
