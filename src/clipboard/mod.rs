// AKClip - Platform-specific clipboard implementations

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
pub use macos::{get_clipboard_content, set_clipboard_content};

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::{get_clipboard_content, set_clipboard_content};

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
pub use windows::{get_clipboard_content, set_clipboard_content};

#[cfg(test)]
mod tests {
    #[test]
    fn test_clipboard_module_compiles() {
        // Verify the clipboard module compiles correctly
        // The actual functionality tests are in platform-specific modules
        assert!(true);
    }
}
