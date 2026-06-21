// linux.rs — Linux clipboard via xclip / wl-copy.
//
// Key fix vs. the original: the clipboard tool forks a background daemon that
// inherits our stdout/stderr. If we leave those as pipes, Command::output()/
// wait() block forever waiting for EOF that the daemon will never send.
// Redirecting the child's stdout/stderr to /dev/null lets akclip exit
// immediately while the daemon survives, orphaned and reparented to init,
// holding the clipboard. This is the "set and exit, clipboard persists"
// behavior you want on a local GUI session.

use std::fs::OpenOptions;
use std::io::Write;
use std::process::{Command, Stdio};
use std::error::Error;

/// A Stdio that points at /dev/null (used to detach the daemon's fds).
fn null_stdio() -> Stdio {
    OpenOptions::new()
        .read(true).write(true)
        .open("/dev/null")
        .map(Stdio::from)
        .unwrap_or_else(|_| Stdio::null())
}

/// Get clipboard content: wl-paste (Wayland) then xclip (X11).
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

    Err("Failed to get clipboard content: clipboard is empty or no tool available".into())
}

/// Set clipboard content: wl-copy (Wayland) then xclip (X11).
///
/// Both tools fork a background daemon to own the clipboard. We redirect
/// their stdout/stderr to /dev/null so the daemon doesn't hold our pipes
/// open — letting akclip exit immediately while the daemon keeps the
/// clipboard alive.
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

    Err("Failed to set clipboard: no wl-copy/xclip found and no display".into())
}