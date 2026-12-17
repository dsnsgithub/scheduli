#[cfg(not(target_arch = "wasm32"))]
pub mod app;
#[cfg(not(target_arch = "wasm32"))]
pub mod assets;
pub mod presets;
pub mod schedule_logic;
#[cfg(not(target_arch = "wasm32"))]
pub mod storage;
#[cfg(not(target_arch = "wasm32"))]
pub mod theme;
pub mod types;
#[cfg(not(target_arch = "wasm32"))]
pub mod views;

/// Browser WebAssembly entry point (for WebGPU/Trunk builds).
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn wasm_main() {
    console_error_panic_hook::set_once();
}
