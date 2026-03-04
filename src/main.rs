use anyhow::Result;
use kengine::{Account, KEngine};

fn main() -> Result<()> {
    let file_path = std::env::args().nth(1).expect("Expected an input csv");
    let mut engine = KEngine::<Account>::new();
    engine.process_csv(&file_path)?;
    engine.print_accounts();
    Ok(())
}
