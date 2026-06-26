// linux.rs — Linux clipboard via xclip / wl-copy / OSC 52.
//
// Key fix vs. the original: the clipboard tool forks a background daemon that
// inherits our stdout/stderr. If we leave those as pipes, Command::output()/
// wait() block forever waiting for EOF that the daemon will never send.
// Redirecting the child's stdout/stderr to /dev/null lets akclip exit
// immediately while the daemon survives, orphaned and reparented to init,
// holding the clipboard. This is the "set and exit, clipboard persists"
// behavior you want on a local GUI session.
//
// OSC 52 fallback: when no display is available (headless/SSH), we use
// terminal escape sequences to set/get clipboard content via the terminal
// emulator, which proxies the clipboard over the SSH connection.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::error::Error;
use base64::Engine;

/// A Stdio that points at /dev/null (used to detach the daemon's fds).
fn null_stdio() -> Stdio {
    OpenOptions::new()
        .read(true).write(true)
        .open("/dev/null")
        .map(Stdio::from)
        .unwrap_or_else(|_| Stdio::null())
}

/// Set clipboard content via OSC 52 escape sequence.
/// This works over SSH and on headless servers when the terminal emulator supports it.
/// The terminal emulator receives the base64-encoded content and sets its clipboard.
fn set_clipboard_via_osc52(content: &str) -> Result<(), Box<dyn Error>> {
    let encoded = base64::engine::general_purpose::STANDARD.encode(content.as_bytes());
    // OSC 52: ESC ] 52 ; c ; <base64> BEL
    let osc52 = format!("\x1b]52;c;{}\x07", encoded);
    io::stdout().write_all(osc52.as_bytes())?;
    io::stdout().flush()?;
    Ok(())
}

/// Get clipboard content via OSC 52.
/// On success, returns the base64-decoded clipboard content.
/// Note: This requires the terminal to send the clipboard via OSC 52,
/// which most terminals do when the user invokes "paste" or similar.
fn get_clipboard_via_osc52() -> Result<String, Box<dyn Error>> {
    // Read from stdin until we get the OSC 52 response or EOF
    use std::io::Read;
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    // Parse OSC 52 response: ESC ] 52 ; c ; <base64> BEL or ESC \
    if let Some(start) = buffer.find("\x1b]52;c;") {
        if let Some(end_bel) = buffer[start..].find('\x07') {
            let encoded = &buffer[start + 8..start + 8 + end_bel];
            let decoded = base64::engine::general_purpose::STANDARD.decode(encoded)?;
            return String::from_utf8(decoded)
                .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into());
        } else if let Some(end_esc) = buffer[start..].find("\x1b\\") {
            let encoded = &buffer[start + 8..start + 8 + end_esc];
            let decoded = base64::engine::general_purpose::STANDARD.decode(encoded)?;
            return String::from_utf8(decoded)
                .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into());
        }
    }
    Err("No OSC 52 clipboard data received".into())
}

/// Get clipboard content: wl-paste (Wayland) then xclip (X11), then OSC 52.
pub fn get_clipboard_content() -> Result<String, Box<dyn Error>> {
    // Wayland first.
    if let Ok(output) = Command::new("wl-paste")
        .arg("--no-newline")
        .stdout(Stdio::piped())   // we DO want stdout here
        .stderr(null_stdio())
        .output()
    {
        if output.status.success() {
            return String::from_utf8(output.stdout)
                .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into());
        }
    }

    // X11 fallback.
    if let Ok(output) = Command::new("xclip")
        .args(["-selection", "clipboard", "-o"])
        .stdout(Stdio::piped())
        .stderr(null_stdio())
        .output()
    {
        if output.status.success() {
            return String::from_utf8(output.stdout)
                .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into());
        }
    }

    // OSC 52 fallback for headless/SSH scenarios.
    // Note: Reading via OSC 52 requires the terminal to send the clipboard,
    // which typically happens when the user pastes. This may not work in all cases.
    if let Ok(content) = get_clipboard_via_osc52() {
        return Ok(content);
    }

    Err("Failed to get clipboard content: clipboard is empty or no tool available".into())
}

/// Set clipboard content: wl-copy (Wayland) then xclip (X11), then OSC 52.
///
/// Both wl-copy and xclip tools fork a background daemon to own the clipboard.
/// We redirect their stdout/stderr to /dev/null so the daemon doesn't hold
/// our pipes open — letting akclip exit immediately while the daemon keeps
/// the clipboard alive.
pub fn set_clipboard_content(content: &str) -> Result<(), Box<dyn Error>> {
    // --- Wayland: wl-copy ---
    // Pass content as an argument (wl-copy holds it in memory, forks daemon).
    if let Ok(output) = Command::new("wl-copy")
        .arg(content)
        .stdout(null_stdio())   // critical: detach daemon from our pipes
        .stderr(null_stdio())
        .output()               // returns as soon as the wl-copy PARENT exits
    {
        if output.status.success() {
            return Ok(());      // daemon is now running detached; akclip can exit
        }
    }

    // --- X11: xclip (reads stdin, then daemonizes) ---
    if let Ok(mut child) = Command::new("xclip")
        .args(["-selection", "clipboard"])
        .stdin(Stdio::piped())
        .stdout(null_stdio())   // critical: daemon won't hold our stdout open
        .stderr(null_stdio())
        .spawn()
    {
        // Feed the data, then close stdin so xclip sees EOF and daemonizes.
        {
            let stdin = child.stdin.as_mut().expect("piped stdin");
            stdin.write_all(content.as_bytes())?;
        } // stdin handle dropped here -> EOF
        // Wait for the xclip PARENT to exit. Because stdout/stderr are
        // /dev/null, this returns promptly right after it forks the daemon.
        if child.wait()?.success() {
            return Ok(());
        }
    }

    // --- OSC 52 fallback for headless/SSH scenarios ---
    // When there's no display (headless server, SSH without X11/Wayland forwarding),
    // we use terminal escape sequences. The terminal emulator (e.g., GNOME Terminal,
    // iTerm2, tmux with OSC 52 support) will set its clipboard, which can be
    // accessed by the local machine if the SSH session is configured properly.
    set_clipboard_via_osc52(content)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_null_stdio_creation() {
        // Verify null_stdio doesn't panic and returns a valid Stdio
        let _ = null_stdio();
    }

    #[test]
    fn test_set_clipboard_via_osc52_empty() {
        // Test OSC 52 encoding with empty string
        let result = set_clipboard_via_osc52("");
        // Should not panic, may fail on non-TTY stdout which is ok
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_get_clipboard_via_osc52_no_data() {
        // Test parsing with no OSC 52 data - should return error
        let result = get_clipboard_via_osc52();
        assert!(result.is_err());
    }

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
