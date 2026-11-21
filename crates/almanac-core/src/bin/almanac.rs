use almanac_core::{
    config::Config,
    pack::Pack,
    runtime::{self, Runtime},
};
use std::path::Path;

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
async fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [command, file, date] if command == "aircraft-history" => {
            let runtime = Runtime::open(Config::load(Path::new(file))?)?;
            println!("{}", serde_json::to_string_pretty(&runtime.aircraft_history(date)?).map_err(|e| e.to_string())?);
        }
        [command, file, year] if command == "content-audit" => {
            let pack = Pack::load(Path::new(file))?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &pack.audit(year.parse().map_err(|_| "Expected release year")?)
                )
                .map_err(|e| e.to_string())?
            );
        }
        [command, file] if command == "check" || command == "refresh" => {
            let config = Config::load(Path::new(file))?;
            let mut runtime = Runtime::open(config)?;
            if command == "refresh" {
                let client = runtime::http_client()?;
                // Each ordinary provider has its own persisted budget.
                for _ in 0..4 {
                    if let Some(request) = runtime.begin_refresh() {
                        runtime.finish_refresh(request.run(&client).await);
                    } else {
                        break;
                    }
                }
            }
            let board = runtime.ready();
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &serde_json::json!({"board":board,"controls":runtime.control_state()})
                )
                .map_err(|e| e.to_string())?
            );
        }
        _ => {
            return Err(
                "Usage: almanac check CONFIG | refresh CONFIG | content-audit PACK YEAR | aircraft-history CONFIG YYYY-MM-DD".into(),
            )
        }
    }
    Ok(())
}
