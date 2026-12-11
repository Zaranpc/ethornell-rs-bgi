//! YukiHub watchdog diagnostics: a tiny lock-protected phase/argument record
//! that the Android host can poll from another thread while the VM is stuck.

use std::sync::Mutex;

static PHASE: Mutex<&'static str> = Mutex::new("vm");
static FILE_EXISTS_ARGS: Mutex<String> = Mutex::new(String::new());

pub fn set_phase(phase: &'static str) {
    if let Ok(mut slot) = PHASE.lock() {
        *slot = phase;
    }
}

pub fn phase() -> String {
    PHASE.lock()
        .map(|slot| (*slot).to_string())
        .unwrap_or_default()
}

pub fn set_file_exists_args(archive: Option<&str>, file: &str) {
    if let Ok(mut slot) = FILE_EXISTS_ARGS.lock() {
        slot.clear();
        match archive {
            Some(archive) => {
                slot.push_str(archive);
            }
            None => slot.push_str("<loose>"),
        }
        slot.push('|');
        slot.push_str(file);
        if slot.len() > 160 {
            slot.truncate(160);
        }
    }
}

pub fn file_exists_args() -> String {
    FILE_EXISTS_ARGS
        .lock()
        .map(|slot| slot.clone())
        .unwrap_or_default()
}