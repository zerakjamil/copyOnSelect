use log::warn;

#[cfg(test)]
use mockall::{automock, predicate::*};

#[cfg_attr(test, automock)]
pub trait TextExtractor {
    fn extract_selected_text(&self) -> Result<String, String>;
    fn check_permissions(&self) -> Result<(), String>;
    fn prompt_permissions(&self);
}

pub struct DummyExtractor;

impl TextExtractor for DummyExtractor {
    fn extract_selected_text(&self) -> Result<String, String> {
        Ok("Dummy text".to_string())
    }

    fn check_permissions(&self) -> Result<(), String> {
        Ok(())
    }

    fn prompt_permissions(&self) {
        warn!("Please grant accessibility permissions (dummy).");
    }
}

// Module for macOS implementation
#[cfg(target_os = "macos")]
pub mod macos;

// Module for Windows implementation
#[cfg(target_os = "windows")]
pub mod windows;

// Module for Linux implementation
#[cfg(target_os = "linux")]
pub mod linux;

pub fn get_extractor() -> Box<dyn TextExtractor> {
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacOsExtractor)
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::WindowsExtractor)
    }
    #[cfg(target_os = "linux")]
    {
        Box::new(linux::LinuxExtractor)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        Box::new(DummyExtractor)
    }
}
