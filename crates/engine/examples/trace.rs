//! Read one request per line and emit one recording per line. A rejected
//! request goes to stderr and returns a non-zero exit code.
use algo_engine::{Request, execute};
use std::io::{self, BufRead, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut output = io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let request: Request = serde_json::from_str(&line)?;
        let recording = execute(&request)?;
        serde_json::to_writer(&mut output, &recording)?;
        writeln!(&mut output)?;
        output.flush()?;
    }
    Ok(())
}
