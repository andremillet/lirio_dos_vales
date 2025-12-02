use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "lirio_dos_vales")]
#[command(about = "CLI para gerenciamento de pacientes")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
    /// Nome da receita a executar
    pub recipe: Option<String>,
    /// Listar e selecionar receitas interativamente
    #[arg(long)]
    pub options: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Inicializar banco de dados e importar CSV
    InitDb {
        /// Caminho para o CSV
        #[arg(short, long, default_value = "idosos_lista.csv")]
        csv_path: String,
    },
    /// Listar pacientes
    ListPatients,
}