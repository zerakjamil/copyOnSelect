use crate::extractor::TextExtractor;
use arboard::Clipboard;
use log::{info, warn};
use rdev::{simulate, EventType, Key};
use std::thread;
use std::time::Duration;

pub struct LinuxExtractor;

impl TextExtractor for LinuxExtractor {
    fn extract_selected_text(&self) -> Result<String, String> {
        info!("Attempting to extract text on Linux by simulating Ctrl+C");

        let delay = Duration::from_millis(20);

        let _ = simulate(&EventType::KeyPress(Key::ControlLeft));
        thread::sleep(delay);
        let _ = simulate(&EventType::KeyPress(Key::KeyC));
        thread::sleep(delay);
        let _ = simulate(&EventType::KeyRelease(Key::KeyC));
        thread::sleep(delay);
        let _ = simulate(&EventType::KeyRelease(Key::ControlLeft));

        // Give the OS clipboard/primary selection time to update
        thread::sleep(Duration::from_millis(150));

        let mut clipboard = match Clipboard::new() {
            Ok(c) => c,
            Err(e) => return Err(format!("Failed to connect to clipboard: {}", e)),
        };

        // Try to get primary selection first (X11 style middle-click clipboard), fallback to standard clipboard
        #[cfg(target_os = "linux")]
        {
            use arboard::GetExtLinux;
            if let Ok(text) = clipboard.get().primary(true).text() {
                if !text.is_empty() {
                    return Ok(text);
                }
            }
        }

        match clipboard.get_text() {
            Ok(text) => Ok(text),
            Err(e) => Err(format!("Failed to retrieve text from clipboard: {}", e)),
        }
    }

    fn check_permissions(&self) -> Result<(), String> {
        Ok(())
    }

    fn prompt_permissions(&self) {
        warn!("Ensure Wayland or X11 compositor supports simulated input if using Wayland.");
    }
}
