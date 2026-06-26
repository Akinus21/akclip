// macOS clipboard implementation using native pbpaste/pbcopy commands

use std::process::{Command, Stdio};
use std::error::Error;

/// Get clipboard content using pbpaste
pub fn get_clipboard_content() -> Result<String, Box<dyn Error>> {
    let output = Command::new("pbpaste")
        .output()
        .map_err(|e| format!("Failed to execute pbpaste: {}", e))?;

    if !output.status.success() {
        return Err("Failed to get clipboard content: pbpaste failed".into());
    }

    String::from_utf8(output.stdout)
        .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into())
}

/// Set clipboard content using pbcopy
pub fn set_clipboard_content(content: &str) -> Result<(), Box<dyn Error>> {
    let mut child = Command::new("pbcopy")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to execute pbcopy: {}", e))?;

    // Explicitly take stdin to ensure it is dropped and the pipe is closed
    // before we wait for the child process to finish
    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        stdin.write_all(content.as_bytes())
            .map_err(|e| format!("Failed to write to pbcopy: {}", e))?;
        // stdin is dropped here, closing the pipe
    }

    let status = child.wait()
        .map_err(|e| format!("Failed to wait for pbcopy: {}", e))?;

    if !status.success() {
        return Err("Failed to set clipboard content: pbcopy failed".into());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_clipboard_content_returns_result() {
        // Test that get_clipboard_content returns a Result (type check)
        fn _check_type(_: Result<String, Box<dyn Error>>) {}
        _check_type(get_clipboard_content());
    }

    #[test]
    fn test_set_clipboard_content_returns_result() {
        // Test that set_clipboard_content returns a Result (type check)
        fn _check_type(_: Result<(), Box<dyn Error>>) {}
        _check_type(set_clipboard_content("test"));
    }
}
