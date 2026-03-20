use crate::extractor::TextExtractor;
use arboard::Clipboard;
use log::{info, warn};
use rdev::{simulate, EventType, Key};
use std::thread;
use std::time::Duration;

pub struct MacOsExtractor;

// Import the macOS accessibility method to check if process is trusted
#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    pub fn AXIsProcessTrusted() -> bool;
}

impl TextExtractor for MacOsExtractor {
    fn extract_selected_text(&self) -> Result<String, String> {
        info!("Attempting to extract text on macOS by simulating Cmd+C");

        // Delay between keystrokes to ensure the OS registers them
        let delay = Duration::from_millis(20);

        let _ = simulate(&EventType::KeyPress(Key::MetaLeft));
        thread::sleep(delay);
        let _ = simulate(&EventType::KeyPress(Key::KeyC));
        thread::sleep(delay);
        let _ = simulate(&EventType::KeyRelease(Key::KeyC));
        thread::sleep(delay);
        let _ = simulate(&EventType::KeyRelease(Key::MetaLeft));

        // Give the OS clipboard time to update
        thread::sleep(Duration::from_millis(75));

        // Read the newly populated clipboard using arboard
        let mut clipboard = match Clipboard::new() {
            Ok(c) => c,
            Err(e) => return Err(format!("Failed to connect to clipboard: {}", e)),
        };

        match clipboard.get_text() {
            Ok(text) => Ok(text),
            Err(e) => Err(format!("Failed to retrieve text from clipboard: {}", e)),
        }
    }

    fn check_permissions(&self) -> Result<(), String> {
        let trusted = unsafe { AXIsProcessTrusted() };
        if trusted {
            Ok(())
        } else {
            Err("Accessibility permissions not granted".to_string())
        }
    }

    fn prompt_permissions(&self) {
        warn!("Please grant Accessibility permissions in System Settings -> Privacy & Security -> Accessibility");
        // We could theoretically pop open the System Settings using `open "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"`, uncomment below if desired:
        // use std::process::Command;
        // let _ = Command::new("open")
        //     .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        //     .spawn();
    }
}
