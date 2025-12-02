# Lirio dos Vales - CLI/TUI para Gerenciamento de Pacientes

Sistema modular para gerenciamento de pacientes em ambiente médico, com interface CLI para automação e TUI interativa. Comandos configuráveis via `config.toml` permitem personalização sem recompilar, facilitando integração com agentes de IA e scripts.

## Funcionalidades

- **CLI Isolada**: Execute comandos diretamente no terminal (e.g., `./lirio_dos_vales --search-patient maria`).
- **TUI Interativa**: Interface visual com chat stream, modos de comando e widgets para produtividade médica.
- **Configuração Declarativa**: Receitas em `config.toml` encapsulam lógica de comandos (paginação, scroll, etc.).
- **Banco de Dados**: SQLite para armazenamento de pacientes, com importação CSV.
- **Modularidade**: Separa CLI de TUI; ideal para automação e manutenção.

## Instalação

1. Clone o repositório: `git clone <url>`.
2. Build: `cargo build --release`.
3. Inicialize DB: `./target/release/lirio_dos_vales init-db`.
4. Execute TUI: `./target/release/lirio_dos_vales` (ou use debug build).

## Uso

### CLI (Terminal Isolado)
```bash
# Inicializar DB
./lirio_dos_vales init-db

# Listar pacientes (página 1)
./lirio_dos_vales list-patients

# Listar página específica
./lirio_dos_vales list-patients --page 2

# Pesquisar pacientes
./lirio_dos_vales search-patient "maria"

# Selecionar paciente
./lirio_dos_vales select-patient 1

# Prescrever
./lirio_dos_vales prescribe "dipirona 500mg"
```

### TUI (Interface Visual)
Execute sem argumentos para TUI:
- Modos: NORMAL (comando/anotação), PROCURAR (busca), CONDUTA (prescrição).
- Comandos: `/list-patients`, `/search-patient`, `/select`, `/prescribe`.
- Atalhos: TAB (modo), F2 (listar), F5 (sync), ESC (clear).
- Widgets: Tabelas para listas, cards para detalhes.

### Configuração
Edite `config.toml` para personalizar:
```toml
[list-patients]
action = "list_patients"
page_size = 10
enable_scroll = true
enable_mouse_scroll = true
max_pages = 5

[search-patient]
action = "search_patient"
max_results = 10
search_fields = "nome,cpf"
enable_fuzzy = true
auto_switch_mode = true
```

## Desenvolvimento

### Arquitetura
- **main.rs**: Roteia para CLI ou TUI.
- **cli.rs**: Define subcomandos Clap.
- **tui.rs**: Interface Ratatui com chat stream.
- **database.rs**: Funções SQLite.
- **config.rs**: Carrega TOML para personalização.

### Extensões
- Suporte JSON em CLI para IA.
- Mais comandos (e.g., evoluções, exames).
- Validação config.
- Cache DB.

## Contribuição
Issues/PRs bem-vindos. Licença: MIT.

Ideal para clínicas e integrações automatizadas!