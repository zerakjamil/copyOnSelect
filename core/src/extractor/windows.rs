zerakjamil@anonymous ~ % cd scratch/copy-on-select && cargo test
warning: unused import: `info`
 --> core/src/extractor.rs:1:11
  |
1 | use log::{info, warn};
  |           ^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: `copy-on-select-core` (lib) generated 1 warning (run `cargo fix --lib -p copy-on-select-core` to apply 1 suggestion)
warning: `copy-on-select-core` (lib test) generated 1 warning (1 duplicate)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.12s
     Running unittests src/main.rs (target/debug/deps/copy_on_select_cli-d3adb29eed9d26e5)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/copy_on_select_core-212df442403b9f39)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/xtask-72c216e88e060c18)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests copy_on_select_core

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

zerakjamil@anonymous copy-on-select % ./install.sh

zsh: permission denied: ./install.sh
zerakjamil@anonymous copy-on-select % sudo ./install.sh
Password:
sudo: ./install.sh: command not found
zerakjamil@anonymous copy-on-select % use crate::extractor::TextExtractor;
use arboard::Clipboard;
use log::{info, warn};
use rdev::{simulate, EventType, Key};
use std::thread;
use std::time::Duration;

pub struct WindowsExtractor;

impl TextExtractor for WindowsExtractor {
    fn extract_selected_text(&self) -> Result<String, String> {
        info!("Attempting to extract text on Windows by simulating Ctrl+C");

        let delay = Duration::from_millis(20);

        // Simulate Ctrl+C
        let _ = simulate(&EventType::KeyPress(Key::ControlLeft));
        thread::sleep(delay);
        let _ = simulate(&EventType::KeyPress(Key::KeyC));
        thread::sleep(delay);
        let _ = simulate(&EventType::KeyRelease(Key::KeyC));
        thread::sleep(delay);
        let _ = simulate(&EventType::KeyRelease(Key::ControlLeft));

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
        // Windows typically doesn't restrict simulating key events to same-session apps
        Ok(())
    }

    fn prompt_permissions(&self) {
        // Not typically needed for Windows unless crossing UIPI boundaries
        warn!("Running with insufficient privileges on Windows might prevent hooking into higher IL processes.");
    }
}
