use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap, Table, Row, Cell},
    Frame,
};
use ratatui::crossterm::event::{self, Event, KeyCode, MouseEventKind};
use std::io;
use tui_textarea::TextArea;
use rusqlite::Connection;
use crate::database::Patient;
use crate::config::load_config;

#[derive(Clone)]
pub enum MessageType {
    User(String),
    Success(String),
    Error(String),
}

#[derive(Clone)]
pub enum MessageContent {
    Text(String),
    Table(Vec<Row<'static>>),
    Card(Vec<String>),
}

pub struct Message {
    pub content: MessageContent,
    pub msg_type: MessageType,
}

#[derive(Clone)]
pub enum Mode {
    Normal,
    Procurar,
    Conduta,
}

pub struct App {
    pub messages: Vec<Message>,
    pub input: TextArea<'static>,
    pub history: Vec<String>,
    pub history_index: Option<usize>,
    pub current_dir: String,
    pub user_info: String,
    pub status: String,
    pub conn: Connection,
    pub selected_patient: Option<Patient>,
    pub pending_tasks: usize,
    pub last_attendance: String,
    pub patient_status: String,
    pub mode: Mode,
    pub search_results: Vec<Patient>,
    pub config: std::collections::HashMap<String, std::collections::HashMap<String, String>>,
    pub current_page: usize,
    pub scroll_offset: usize,
}

impl App {
    pub fn new() -> Self {
        let conn = Connection::open("patients.db").unwrap();
        crate::database::init_db(&conn).unwrap();
        let config = load_config().unwrap_or_default();

        let mut input = TextArea::default();
        input.set_placeholder_text("Digite comando ou anotação...");
        input.set_cursor_style(Style::default().fg(Color::Rgb(189, 147, 249))); // Roxo

        Self {
            messages: vec![],
            input,
            history: vec![],
            history_index: None,
            current_dir: "~/lirio_dos_vales".to_string(),
            user_info: "Andre Millet @andremillet Medico".to_string(),
            status: "Gerenciamento · lirio_dos_vales · 15.3s".to_string(),
            conn,
            selected_patient: None,
            pending_tasks: 12,
            last_attendance: "28/11".to_string(),
            patient_status: "Estável".to_string(),
            mode: Mode::Normal,
            search_results: vec![],
            config,
            current_page: 1,
            scroll_offset: 0,
        }
    }

    pub fn add_message(&mut self, content: MessageContent, msg_type: MessageType) {
        self.messages.push(Message {
            content,
            msg_type,
        });
    }

    pub fn update_input_placeholder(&mut self) {
        let placeholder = match self.mode {
            Mode::Normal => "Digite comando ou anotação...",
            Mode::Procurar => "Digite nome, CPF ou leito...",
            Mode::Conduta => "Prescrever ou solicitar...",
        };
        self.input.set_placeholder_text(placeholder);
    }

    pub fn parse_command(&mut self, input: &str) {
        let wrapped_input = match self.mode {
            Mode::Normal => input.to_string(),
            Mode::Procurar => format!("/search-patient query=\"{}\"", input),
            Mode::Conduta => format!("/prescribe text=\"{}\"", input),
        };
        let parts: Vec<&str> = wrapped_input.split_whitespace().collect();
        let command = parts.get(0).unwrap_or(&"").trim_start_matches('/');
        if let Some(recipe) = self.config.get(command) {
            let recipe = recipe.clone();
            let action = recipe.get("action").unwrap_or(&"unknown".to_string()).clone();
            match action.as_str() {
                "list_patients" => {
                    let page = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
                    self.list_patients(page, &recipe);
                }
                "search_patient" => {
                    if let Some(query_start) = wrapped_input.find("query=\"") {
                        let query = &wrapped_input[query_start + 7..wrapped_input.len() - 1];
                        self.search_patients(query, &recipe);
                    } else if recipe.get("auto_switch_mode").unwrap_or(&"false".to_string()) == "true" {
                        self.mode = Mode::Procurar;
                        self.update_input_placeholder();
                        self.add_message(MessageContent::Text("Modo PROCURAR ativado. Digite a consulta.".to_string()), MessageType::Success("".to_string()));
                        return;
                    }
                }
                "select_patient" => {
                    if let Some(id_str) = parts.get(1) {
                        if let Ok(id) = id_str.parse::<usize>() {
                            self.select_patient(id, &recipe);
                        }
                    }
                }
                "prescribe" => {
                    if let Some(text_start) = wrapped_input.find("text=\"") {
                        let text = &wrapped_input[text_start + 6..wrapped_input.len() - 1];
                        self.prescribe(text);
                    } else if recipe.get("auto_switch_mode").unwrap_or(&"false".to_string()) == "true" {
                        self.mode = Mode::Conduta;
                        self.update_input_placeholder();
                        self.add_message(MessageContent::Text("Modo CONDUTA ativado. Digite a prescrição.".to_string()), MessageType::Success("".to_string()));
                        return;
                    }
                }
                _ => self.add_message(MessageContent::Text("Ação desconhecida.".to_string()), MessageType::Error("".to_string())),
            }
        } else {
            // Handle non-recipe commands
            match command {
                "next-page" => {
                    if let Some(recipe) = self.config.get("list-patients") {
                        let recipe = recipe.clone();
                        let max_pages: usize = recipe.get("max_pages").unwrap_or(&"5".to_string()).parse().unwrap_or(5);
                        if self.current_page < max_pages {
                            self.list_patients(self.current_page + 1, &recipe);
                        } else {
                            self.add_message(MessageContent::Text("Página máxima atingida.".to_string()), MessageType::Error("".to_string()));
                        }
                    }
                }
                "prev-page" => {
                    if self.current_page > 1 {
                        if let Some(recipe) = self.config.get("list-patients") {
                            let recipe = recipe.clone();
                            self.list_patients(self.current_page - 1, &recipe);
                        }
                    } else {
                        self.add_message(MessageContent::Text("Já na primeira página.".to_string()), MessageType::Error("".to_string()));
                    }
                }
                _ => self.add_message(MessageContent::Text("Comando não encontrado na configuração.".to_string()), MessageType::Error("".to_string())),
            }
        }
    }

    pub fn list_patients(&mut self, page: usize, recipe: &std::collections::HashMap<String, String>) {
        let page_size: usize = recipe.get("page_size").unwrap_or(&"10".to_string()).parse().unwrap_or(10);
        let max_pages: usize = recipe.get("max_pages").unwrap_or(&"5".to_string()).parse().unwrap_or(5);
        if page > max_pages {
            self.add_message(MessageContent::Text("Página máxima atingida.".to_string()), MessageType::Error("".to_string()));
            return;
        }
        self.current_page = page;
        match crate::database::list_patients(&self.conn, page, page_size) {
            Ok(patients) => {
                if patients.is_empty() && page > 1 {
                    self.add_message(MessageContent::Text("Fim da lista.".to_string()), MessageType::Success("".to_string()));
                    return;
                }
                self.search_results = patients.clone();
                let rows: Vec<Row> = patients.into_iter().enumerate().map(|(i, p)| {
                    Row::new(vec![
                        Cell::from(((page - 1) * page_size + i + 1).to_string()),
                        Cell::from(p.nome),
                        Cell::from(p.cpf),
                    ])
                }).collect();
                self.add_message(MessageContent::Table(rows), MessageType::Success("".to_string()));
            }
            Err(_) => self.add_message(MessageContent::Text("Erro ao listar pacientes.".to_string()), MessageType::Error("".to_string())),
        }
    }

    pub fn search_patients(&mut self, query: &str, recipe: &std::collections::HashMap<String, String>) {
        let max_results: usize = recipe.get("max_results").unwrap_or(&"10".to_string()).parse().unwrap_or(10);
        match crate::database::search_patients(&self.conn, query).map(|p| p.into_iter().take(max_results).collect::<Vec<_>>()) {
            Ok(patients) => {
                self.search_results = patients.clone();
                let rows: Vec<Row> = patients.into_iter().enumerate().map(|(i, p)| {
                    Row::new(vec![
                        Cell::from((i + 1).to_string()),
                        Cell::from(p.nome),
                        Cell::from(p.cpf),
                    ])
                }).collect();
                self.add_message(MessageContent::Table(rows), MessageType::Success("".to_string()));
            }
            Err(_) => self.add_message(MessageContent::Text("Erro na busca.".to_string()), MessageType::Error("".to_string())),
        }
    }

    pub fn select_patient(&mut self, id: usize, recipe: &std::collections::HashMap<String, String>) {
        if id > 0 && id <= self.search_results.len() {
            self.selected_patient = Some(self.search_results[id - 1].clone());
            if recipe.get("auto_update_header").unwrap_or(&"true".to_string()) == "true" {
                // Update pending, etc. placeholder
                self.pending_tasks = 2;
                self.last_attendance = "28/11".to_string();
                self.patient_status = "Estável".to_string();
            }
            let patient = &self.selected_patient.as_ref().unwrap();
            let card = vec![
                format!("Diagnósticos: {}", patient.dados_clinicos.as_ref().and_then(|d| d.get("diagnosticos").and_then(|v| v.as_str())).unwrap_or("N/A")),
                format!("Medicamentos: {}", patient.dados_clinicos.as_ref().and_then(|d| d.get("medicamentos").and_then(|v| v.as_str())).unwrap_or("N/A")),
            ];
            self.add_message(MessageContent::Card(card), MessageType::Success("".to_string()));
        } else {
            self.add_message(MessageContent::Text("ID inválido.".to_string()), MessageType::Error("".to_string()));
        }
    }

    pub fn prescribe(&mut self, text: &str) {
        // Placeholder: log or process prescription
        self.add_message(MessageContent::Text(format!("Prescrição registrada: {}", text)), MessageType::Success("".to_string()));
    }

    pub fn handle_input(&mut self) -> bool {
        if let Ok(event) = event::read() {
            match event {
                Event::Key(key) => {
                    match key.code {
                        KeyCode::Enter => {
                            let input_text = self.input.lines().join("");
                            if !input_text.trim().is_empty() {
                                self.history.push(input_text.clone());
                                self.add_message(MessageContent::Text(format!("> {}", input_text)), MessageType::User(input_text.clone()));
                                // Parse command here
                                self.parse_command(&input_text);
                                self.input = TextArea::default();
                                self.update_input_placeholder();
                                self.input.set_cursor_style(Style::default().fg(Color::Rgb(189, 147, 249)));
                            }
                        }
                        KeyCode::Esc => {
                            self.input = TextArea::default();
                            self.update_input_placeholder();
                            self.input.set_cursor_style(Style::default().fg(Color::Rgb(189, 147, 249)));
                        }
                        KeyCode::Tab => {
                            self.mode = match self.mode {
                                Mode::Normal => Mode::Procurar,
                                Mode::Procurar => Mode::Conduta,
                                Mode::Conduta => Mode::Normal,
                            };
                            self.update_input_placeholder();
                        }
                        KeyCode::F(2) => {
                            self.input = TextArea::from(vec!["/list-patients".to_string()]);
                            self.update_input_placeholder();
                        }
                        KeyCode::F(5) => {
                            self.add_message(MessageContent::Text("Sincronização realizada.".to_string()), MessageType::Success("".to_string()));
                        }
                        KeyCode::Up => {
                            if !self.history.is_empty() {
                                let idx = self.history_index.unwrap_or(self.history.len());
                                if idx > 0 {
                                    self.history_index = Some(idx - 1);
                                    self.input = TextArea::from(self.history[idx - 1].clone().lines().collect::<Vec<_>>());
                                    self.update_input_placeholder();
                                }
                            }
                        }
                        KeyCode::Down => {
                            if let Some(idx) = self.history_index {
                                if idx < self.history.len() - 1 {
                                    self.history_index = Some(idx + 1);
                                    self.input = TextArea::from(self.history[idx + 1].clone().lines().collect::<Vec<_>>());
                                    self.update_input_placeholder();
                                } else {
                                    self.history_index = None;
                                    self.input = TextArea::default();
                                    self.update_input_placeholder();
                                }
                            }
                        }
                        _ => {
                            self.input.input(key);
                        }
                    }
                }
                Event::Mouse(mouse) => {
                    if let Some(recipe) = self.config.get("list-patients") {
                        if recipe.get("enable_mouse_scroll").unwrap_or(&"false".to_string()) == "true" {
                            match mouse.kind {
                                MouseEventKind::ScrollUp => {
                                    if self.scroll_offset > 0 {
                                        self.scroll_offset -= 1;
                                    }
                                }
                                MouseEventKind::ScrollDown => {
                                    self.scroll_offset += 1; // Allow scrolling down
                                }
                                _ => {}
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        true
    }
}

pub fn draw(frame: &mut Frame, app: &mut App) {
    let size = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(10),   // Viewport
            Constraint::Length(1), // Divider
            Constraint::Length(4), // Input
            Constraint::Length(1), // Footer
        ])
        .split(size);

    // Header
    let header_lines = if let Some(patient) = &app.selected_patient {
        let age = 87; // placeholder, calculate from data_nascimento
        vec![
            Line::from(vec![
                Span::styled("┃", Style::default().fg(Color::Rgb(98, 114, 164)).bg(Color::Black)),
                Span::styled(format!("Sr. {}", patient.nome), Style::default().fg(Color::Rgb(212, 212, 212)).bg(Color::Black).add_modifier(Modifier::BOLD)),
                Span::styled(format!("Pendências: {} | Último Atend: {} | Status: {}", app.pending_tasks, app.last_attendance, app.patient_status), Style::default().fg(Color::Rgb(255, 215, 0)).bg(Color::Black)),
            ]),
            Line::from(vec![
                Span::styled("Quarto 104-B • 87 anos", Style::default().fg(Color::Rgb(98, 114, 164)).bg(Color::Black)),
            ]),
        ]
    } else {
        vec![
            Line::from(vec![
                Span::styled("┃", Style::default().fg(Color::Rgb(98, 114, 164)).bg(Color::Black)),
                Span::styled("# Visão Geral / Plantão", Style::default().fg(Color::Rgb(212, 212, 212)).bg(Color::Black).add_modifier(Modifier::BOLD)),
                Span::styled(format!("Pendências Totais: {} | Última Sync: 10:00", app.pending_tasks), Style::default().fg(Color::Rgb(98, 114, 164)).bg(Color::Black)),
            ]),
            Line::from(vec![
                Span::styled("Aguardando seleção de paciente...", Style::default().fg(Color::Rgb(98, 114, 164)).bg(Color::Black)),
            ]),
        ]
    };
    let header = Paragraph::new(header_lines)
        .block(Block::default().bg(Color::Black).borders(Borders::NONE));
    frame.render_widget(header, chunks[0]);

    // Viewport - render messages as widgets
    let mut y_offset = 0;
    for msg in &app.messages {
        let style = match msg.msg_type {
            MessageType::User(_) => Style::default().fg(Color::Rgb(189, 147, 249)),
            MessageType::Success(_) => Style::default().fg(Color::Rgb(80, 250, 123)),
            MessageType::Error(_) => Style::default().fg(Color::Rgb(255, 85, 85)),
        };
        match &msg.content {
            MessageContent::Text(text) => {
                let para = Paragraph::new(Line::from(Span::styled(text, style.bg(Color::Black))))
                    .wrap(Wrap { trim: false });
                let height = 1;
                if y_offset + height <= chunks[1].height as usize {
                    let area = ratatui::layout::Rect {
                        x: chunks[1].x,
                        y: chunks[1].y + y_offset as u16,
                        width: chunks[1].width,
                        height: height as u16,
                    };
                    frame.render_widget(para, area);
                }
                y_offset += height;
            }
            MessageContent::Table(rows) => {
                let table = Table::new(rows.clone(), vec![Constraint::Length(3), Constraint::Min(10), Constraint::Length(14)])
                    .header(Row::new(vec!["#", "Nome", "CPF"]).style(Style::default().fg(Color::Rgb(255, 215, 0)).bg(Color::Black)))
                    .block(Block::default().bg(Color::Black).borders(Borders::ALL).title("Resultados"));
                let height = rows.len() + 3; // header + borders
                if y_offset + height <= chunks[1].height as usize {
                    let area = ratatui::layout::Rect {
                        x: chunks[1].x,
                        y: chunks[1].y + y_offset as u16,
                        width: chunks[1].width,
                        height: height as u16,
                    };
                    frame.render_widget(table, area);
                }
                y_offset += height;
            }
            MessageContent::Card(lines) => {
                let text: Vec<Line> = lines.iter().map(|l| Line::from(Span::styled(l, style))).collect();
                let para = Paragraph::new(text)
                    .block(Block::default().bg(Color::Black).borders(Borders::ALL).title("Dados do Paciente"));
                let height = lines.len() + 2;
                if y_offset + height <= chunks[1].height as usize {
                    let area = ratatui::layout::Rect {
                        x: chunks[1].x,
                        y: chunks[1].y + y_offset as u16,
                        width: chunks[1].width,
                        height: height as u16,
                    };
                    frame.render_widget(para, area);
                }
                y_offset += height;
            }
        }
    }

    // Divider
    let divider = Paragraph::new(Line::from(vec![
        Span::styled("▣ ", Style::default().fg(Color::Rgb(189, 147, 249)).bg(Color::Black)),
        Span::styled(&app.status, Style::default().fg(Color::Rgb(98, 114, 164)).bg(Color::Black)),
    ]))
    .alignment(Alignment::Center)
    .block(Block::default().bg(Color::Black).borders(Borders::NONE));
    frame.render_widget(divider, chunks[2]);

    // Input
    let mode_badge = match app.mode {
        Mode::Normal => "[NORMAL]",
        Mode::Procurar => "[PROCURAR]",
        Mode::Conduta => "[CONDUTA]",
    };
    let mode_color = match app.mode {
        Mode::Normal => Color::Rgb(189, 147, 249), // Roxo
        Mode::Procurar => Color::Rgb(0, 255, 255), // Ciano
        Mode::Conduta => Color::Rgb(255, 165, 0), // Laranja
    };
    let input_block = Block::default()
        .bg(Color::Black)
        .borders(Borders::NONE)
        .title(Line::from(vec![
            Span::styled("┃ ", Style::default().fg(Color::Rgb(189, 147, 249)).bg(Color::Black)),
            Span::styled(mode_badge, Style::default().fg(mode_color).bg(Color::Black)),
        ]));
    app.input.set_block(input_block);
    frame.render_widget(&app.input, chunks[3]);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled("Lirio CLI • Care System Active", Style::default().fg(Color::Rgb(98, 114, 164)).bg(Color::Black)),
        Span::styled("                          TAB: Mudar Modo · F2: Listar · F5: Sync · ESC: Clear", Style::default().fg(Color::Rgb(98, 114, 164)).bg(Color::Black)),
    ]))
    .block(Block::default().bg(Color::Black).borders(Borders::NONE));
    frame.render_widget(footer, chunks[4]);
}

pub fn run_tui() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut terminal = ratatui::Terminal::new(CrosstermBackend::new(io::stdout()))?;
    crossterm::terminal::enable_raw_mode()?;
    crossterm::execute!(io::stdout(), crossterm::terminal::EnterAlternateScreen, crossterm::event::EnableMouseCapture)?;

    let mut app = App::new();

    loop {
        terminal.draw(|frame| draw(frame, &mut app))?;
        if !app.handle_input() {
            break;
        }
    }

    crossterm::execute!(io::stdout(), crossterm::terminal::LeaveAlternateScreen, crossterm::event::DisableMouseCapture)?;
    crossterm::terminal::disable_raw_mode()?;
    Ok(())
}