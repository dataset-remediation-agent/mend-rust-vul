use std::io;
use std::process::Command;

pub fn execute(command: &str) -> io::Result<()> {
    let parts: Vec<&str> = command.split_whitespace().collect();
    if parts.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Empty command"));
    }

    Command::new(parts[0])
        .args(&parts[1..])
        .output()?;

    Ok(())
}
