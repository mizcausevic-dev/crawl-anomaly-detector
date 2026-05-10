use std::process;

fn main() {
    if let Err(error) = crawl_anomaly_detector::cli::run_from_env() {
        eprintln!("error: {error}");
        process::exit(1);
    }
}
