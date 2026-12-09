use std::fs;

fn main() -> std::io::Result<()> {
    fs::write("notes.txt", "Hello, Rust!")?;
    Ok(())
}
