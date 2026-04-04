use anyhow::Result;

fn main() {
    match sample_with_error() {
        Ok(value) => println!("Success: {}", value),
        Err(e) => println!("Error: {}", e),
    }
}

fn sample_with_error() -> Result<String> {
    Err(anyhow::anyhow!("Something went wrong"))
}
