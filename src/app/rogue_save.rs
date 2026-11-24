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
pub(super) fn write(text: &str) {
    if let Some(path) = path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, text);
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn clear() {
    if let Some(path) = path() {
        let _ = std::fs::remove_file(path);
    }
}
#[cfg(target_arch = "wasm32")]
const KEY: &str = "battleblocks.rogue.v1";
#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}
#[cfg(target_arch = "wasm32")]
pub(super) fn read() -> Option<String> {
    storage()?.get_item(KEY).ok().flatten()
}
#[cfg(target_arch = "wasm32")]
pub(super) fn write(text: &str) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(KEY, text);
    }
}
#[cfg(target_arch = "wasm32")]
pub(super) fn clear() {
    if let Some(storage) = storage() {
        let _ = storage.remove_item(KEY);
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
        let _ = std::fs::write(path, heat.to_string());
    }
}
#[cfg(target_arch = "wasm32")]
const HEAT_KEY: &str = "battleblocks.rogue.heat";
#[cfg(target_arch = "wasm32")]
pub(super) fn read_heat() -> u8 {
    storage()
        .and_then(|storage| storage.get_item(HEAT_KEY).ok().flatten())
        .and_then(|text| text.parse().ok())
        .unwrap_or(0)
}
#[cfg(target_arch = "wasm32")]
pub(super) fn write_heat(heat: u8) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(HEAT_KEY, &heat.to_string());
    }
}
