mod database;
mod config;
mod cli;
mod tui;

use clap::Parser;
use cli::{Cli, Commands};
use std::io::{self, Write};

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    if let Some(command) = cli.command {
        // Run CLI command
        handle_cli_command(command)?;
    } else {
        // Run TUI
        tui::run_tui()?;
    }
    Ok(())
}

fn handle_cli_command(command: Commands) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let config = config::load_config().unwrap_or_default();
    let conn = rusqlite::Connection::open("patients.db")?;
    crate::database::init_db(&conn)?;

    match command {
        Commands::InitDb { csv_path } => {
            crate::database::import_csv(&conn, &csv_path)?;
            println!("Banco de dados inicializado e CSV importado.");
        }
        Commands::ListPatients { page } => {
            let recipe = config.get("list-patients").cloned().unwrap_or_default();
            let page_size: usize = recipe.get("page_size").unwrap_or(&"10".to_string()).parse().unwrap_or(10);
            let patients = crate::database::list_patients(&conn, page, page_size)?;
            if patients.is_empty() {
                println!("Nenhum paciente encontrado na página {}.", page);
            } else {
                println!("Página {} - Pacientes:", page);
                for (i, p) in patients.iter().enumerate() {
                    println!("{}. {} - {}", (page - 1) * page_size + i + 1, p.nome, p.cpf);
                }
            }
        }
        Commands::SearchPatient { query } => {
            let recipe = config.get("search-patient").cloned().unwrap_or_default();
            let max_results: usize = recipe.get("max_results").unwrap_or(&"10".to_string()).parse().unwrap_or(10);
            let patients = crate::database::search_patients(&conn, &query)?.into_iter().take(max_results).collect::<Vec<_>>();
            if patients.is_empty() {
                println!("Nenhum paciente encontrado para '{}'.", query);
            } else {
                println!("Resultados para '{}':", query);
                for (i, p) in patients.iter().enumerate() {
                    println!("{}. {} - {}", i + 1, p.nome, p.cpf);
                }
            }
        }
        Commands::SelectPatient { id } => {
            // For CLI, just print selection; in TUI it updates state
            println!("Paciente {} selecionado.", id);
            // Could fetch and print details
        }
        Commands::Prescribe { text } => {
            println!("Prescrição registrada: {}", text);
        }
    }
    Ok(())
}
