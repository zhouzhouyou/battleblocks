//! Platform-local persistence for the bounty trail. Only interlude state is saved.
#[cfg(not(target_arch = "wasm32"))]
fn path() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(std::path::PathBuf::from(home).join(".battleblocks-rogue.save"))
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn read() -> Option<String> {
    std::fs::read_to_string(path()?).ok()
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn write(text: &str) -> bool {
    path().is_some_and(|path| replace_file(&path, text).is_ok())
}
#[cfg(not(target_arch = "wasm32"))]
fn replace_file(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // A sibling file keeps the replacement on the same filesystem.
    let mut temporary_name = path.as_os_str().to_os_string();
    temporary_name.push(format!(
        ".{}.{}.tmp",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    let temporary = std::path::PathBuf::from(temporary_name);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let written = file
        .write_all(text.as_bytes())
        .and_then(|_| file.sync_all());
    drop(file);
    let result = written.and_then(|_| std::fs::rename(&temporary, path));
    if result.is_err() {
        let _ = std::fs::remove_file(temporary);
    }
    result
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn clear() {
    if let Some(path) = path() {
        let _ = std::fs::remove_file(path);
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn heat_path() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(std::path::PathBuf::from(home).join(".battleblocks-rogue-heat"))
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn read_heat() -> u8 {
    heat_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn write_heat(heat: u8) {
    if let Some(path) = heat_path() {
        let _ = replace_file(&path, &heat.to_string());
    }
}
#[cfg(target_arch = "wasm32")]
mod web {
    const RUN: u32 = 0;
    const HEAT: u32 = 1;

    extern "C" {
        fn bb_rogue_save_read(key: u32, ptr: *mut u8, capacity: usize) -> usize;
        fn bb_rogue_save_write(key: u32, ptr: *const u8, len: usize) -> u32;
    }

    fn read_key(key: u32) -> Option<String> {
        let len = unsafe { bb_rogue_save_read(key, std::ptr::null_mut(), 0) };
        if len == 0 {
            return None;
        }
        let mut bytes = vec![0; len];
        let copied = unsafe { bb_rogue_save_read(key, bytes.as_mut_ptr(), bytes.len()) };
        if copied != len {
            return None;
        }
        String::from_utf8(bytes).ok()
    }

    pub(in crate::app) fn read() -> Option<String> {
        read_key(RUN)
    }

    pub(in crate::app) fn write(text: &str) -> bool {
        unsafe { bb_rogue_save_write(RUN, text.as_ptr(), text.len()) != 0 }
    }

    pub(in crate::app) fn clear() {
        unsafe { bb_rogue_save_write(RUN, std::ptr::null(), 0) };
    }

    pub(in crate::app) fn read_heat() -> u8 {
        read_key(HEAT)
            .and_then(|text| text.parse().ok())
            .unwrap_or(0)
    }

    pub(in crate::app) fn write_heat(heat: u8) {
        let text = heat.to_string();
        unsafe { bb_rogue_save_write(HEAT, text.as_ptr(), text.len()) };
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) use web::{clear, read, read_heat, write, write_heat};

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn reduced_motion() -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
pub(super) fn reduced_motion() -> bool {
    extern "C" {
        fn bb_rogue_reduced_motion() -> u32;
    }
    unsafe { bb_rogue_reduced_motion() != 0 }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    #[test]
    fn replacement_updates_the_save_and_cleans_up_on_failure() {
        let path =
            std::env::temp_dir().join(format!("battleblocks-save-test-{}", std::process::id()));
        let save = path.join("run");
        replace_file(&save, "old checkpoint").unwrap();
        replace_file(&save, "new checkpoint").unwrap();
        assert_eq!(std::fs::read_to_string(save).unwrap(), "new checkpoint");

        let directory = path.join("directory");
        std::fs::create_dir(&directory).unwrap();
        assert!(replace_file(&directory, "cannot replace a directory").is_err());
        assert_eq!(std::fs::read_dir(&path).unwrap().count(), 2);
        std::fs::remove_dir_all(path).unwrap();
    }
}
