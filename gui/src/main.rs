#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

slint::include_modules!();

// Declared first: it exports the `trf!` macro used by the other modules.
#[macro_use]
mod i18n;

mod app;
mod backend;
mod editor_state;
mod project_files;
mod quick_stats;
mod visuals;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    app::run()
}
