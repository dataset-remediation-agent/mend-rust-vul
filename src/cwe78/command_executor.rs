use std::io;
use std::process::Command;

pub fn execute(command: &str) -> io::Result<()> {
    let parts: Vec<&str> = command.split_whitespace().collect();
    if parts.len() != 1 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Command must not include arguments",
        ));
    }

    Command::new(parts[0]).output()?;

    Ok(())
}
