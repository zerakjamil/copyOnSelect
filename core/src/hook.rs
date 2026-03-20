use crate::extractor::get_extractor;
use log::{debug, info};
use rdev::{listen, Button, EventType};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HookState {
    Idle,
    Selecting(Instant),
}

pub fn start_hook() -> Result<(), Box<dyn std::error::Error>> {
    info!("Starting global mouse hook...");

    let mut state = HookState::Idle;
    let extractor = get_extractor();

    if let Err(e) = extractor.check_permissions() {
        extractor.prompt_permissions();
        return Err(e.into());
    }

    listen(move |event| match event.event_type {
        EventType::ButtonPress(Button::Left) => {
            debug!("Left mouse down");
            state = HookState::Selecting(Instant::now());
        }
        EventType::ButtonRelease(Button::Left) => {
            debug!("Left mouse up");
            if let HookState::Selecting(start) = state {
                if start.elapsed() > Duration::from_millis(200) {
                    info!("Drag detected, triggering copy-on-select...");
                    if let Ok(text) = extractor.extract_selected_text() {
                        info!("Copied: {}", text);
                    }
                }
            }
            state = HookState::Idle;
        }
        _ => {}
    })
    .map_err(|e| format!("Hook error: {:?}", e).into())
}

#[cfg(test)]
#[path = "hook_test.rs"]
mod hook_test;
