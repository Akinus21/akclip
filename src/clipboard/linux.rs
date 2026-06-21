// linux.rs — Linux clipboard implementation.
//
// Strategy (highest priority first):
//   1. Custom command from AKCLIP_GET_CMD / AKCLIP_SET_CMD   (handled in main.rs)
//   2. OSC 52 escape sequence  -> works over SSH, tmux, headless, any distro
//   3. wl-copy / wl-paste      -> Wayland
//   4. xclip                  -> X11
//
// OSC 52 is preferred whenever there is no local display server, OR the
// session looks remote (SSH), OR the user forces it with AKCLIP_OSC52=1.

use std::env;
use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::error::Error;

/// True if we should prefer OSC 52 (terminal escape) over native tools.
fn prefer_osc52() -> bool {
    if env::var("AKCLIP_OSC52").map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(false) {
        return true;
    }
    // Forced native? Then don't use osc52.
    if let Ok(m) = env::var("AKCLIP_METHOD") {
        if m == "xclip" || m == "wlcopy" {
            return false;
        }
        if m == "osc52" {
            return true;
        }
    }
    // No display server at all -> only OSC 52 can reach a clipboard.
    let has_display = env::var_os("DISPLAY").is_some() || env::var_os("WAYLAND_DISPLAY").is_some();
    let is_remote = env::var_os("SSH_CONNECTION").is_some()
        || env::var_os("SSH_CLIENT").is_some()
        || env::var_os("SSH_TTY").is_some();
    !has_display || is_remote
}

/// Write bytes to the controlling terminal (not stdout, so piped output stays clean).
fn write_to_tty(bytes: &[u8]) -> io::Result<()> {
    use std::fs::OpenOptions;
    let mut f = OpenOptions::new().write(true).open("/dev/tty")?;
    f.write_all(bytes)?;
    Ok(())
}

/// Emit an OSC 52 "set clipboard" sequence: ESC ] 52 ; c ; <base64> BEL
fn osc52_set(content: &str) -> io::Result<()> {
    // base64-encode the raw UTF-8 bytes (no trailing newline).
    let b64 = base64_encode(content.as_bytes());
    let mut seq = Vec::with_capacity(b64.len() + 16);
    seq.extend_from_slice(b"\x1b]52;c;");
    seq.extend_from_slice(b64.as_bytes());
    seq.push(0x07); // BEL
    write_to_tty(&seq)
}

/// Emit an OSC 52 "query clipboard" sequence (Pd = "?"). The terminal replies
/// on the same OSC with the base64 contents. Reading it reliably is hard
/// (many terminals prompt the user for security), so we only use it as a
/// last-resort read path.
fn osc52_get() -> Result<String, Box<dyn Error>> {
    // Query: ESC ] 52 ; c ; ? BEL
    write_to_tty(b"\x1b]52;c;?\x07")?;
    // NOTE: Reading the terminal's reply from /dev/tty is unreliable and
    // terminal-dependent. We return an error so callers fall back to native
    // tools for `get`. (OSC 52 is really a *set* mechanism.)
    Err("OSC 52 clipboard readback is not supported; use a native tool for `get`".into())
}

/// Minimal base64 encoder (avoids pulling a crate just for this).
fn base64_encode(input: &[u8]) -> String {
    const TBL: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TBL[((n >> 18) & 0x3f) as usize] as char);
        out.push(TBL[((n >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TBL[((n >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TBL[(n & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Get clipboard content.
pub fn get_clipboard_content() -> Result<String, Box<dyn Error>> {
    // OSC 52 is a poor `get` mechanism; prefer native tools first, then osc52.
    if !prefer_osc52() {
        // Wayland
        if let Ok(output) = Command::new("wl-paste").arg("--no-newline").output() {
            if output.status.success() {
                return String::from_utf8(output.stdout)
                    .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into());
            }
        }
        // X11
        if let Ok(output) = Command::new("xclip")
            .args(["-selection", "clipboard", "-o"])
            .output()
        {
            if output.status.success() {
                return String::from_utf8(output.stdout)
                    .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into());
            }
        }
    }
    // Last resort: OSC 52 query (may trigger a terminal permission prompt).
    osc52_get()
}

/// Set clipboard content.
pub fn set_clipboard_content(content: &str) -> Result<(), Box<dyn Error>> {
    // OSC 52 first when remote/headless/forced: nothing has to stay alive.
    if prefer_osc52() {
        osc52_set(content)?;
        return Ok(());
    }

    // Wayland: wl-copy forks into the background by default to keep serving,
    // so after `.output()` returns the data stays owned by the wl-copy daemon.
    if let Ok(output) = Command::new("wl-copy").arg(content).output() {
        if output.status.success() {
            return Ok(());
        }
    }

    // X11: xclip daemonizes itself to own the clipboard; write via stdin.
    if let Ok(mut child) = Command::new("xclip")
        .args(["-selection", "clipboard"])
        .stdin(Stdio::piped())
        .spawn()
    {
        {
            let stdin = child.stdin.as_mut().expect("piped stdin");
            stdin.write_all(content.as_bytes())?;
        }
        // child stdin dropped here -> xclip reads EOF, forks daemon, parent exits.
        if child.wait()?.success() {
            return Ok(());
        }
    }

    // Final fallback for headless/no-tool cases: OSC 52 via the terminal.
    osc52_set(content)?;
    Ok(())
}