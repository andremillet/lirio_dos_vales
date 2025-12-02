mod database;
mod config;
mod cli;
mod tui;



fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    // For now, run TUI directly
    tui::run_tui()?;
    Ok(())
}
