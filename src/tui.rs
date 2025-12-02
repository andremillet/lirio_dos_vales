use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};
use ratatui::crossterm::event::{self, Event, KeyCode};
use std::io;
use tui_textarea::TextArea;

#[derive(Clone)]
pub enum MessageType {
    User(String),
    Success(String),
    Error(String),
}

pub struct Message {
    pub content: String,
    pub msg_type: MessageType,
}

pub struct App {
    pub messages: Vec<Message>,
    pub input: TextArea<'static>,
    pub history: Vec<String>,
    pub history_index: Option<usize>,
    pub current_dir: String,
    pub user_info: String,
    pub status: String,
}

impl App {
    pub fn new() -> Self {
        let mut input = TextArea::default();
        input.set_placeholder_text("Digite /comando...");
        input.set_cursor_style(Style::default().fg(Color::Rgb(189, 147, 249))); // Roxo

        Self {
            messages: vec![],
            input,
            history: vec![],
            history_index: None,
            current_dir: "~/lirio_dos_vales".to_string(),
            user_info: "Andre Millet @andremillet Medico".to_string(),
            status: "Gerenciamento · lirio_dos_vales · 15.3s".to_string(),
        }
    }

    pub fn add_message(&mut self, msg_type: MessageType) {
        let content = match &msg_type {
            MessageType::User(s) => format!("> {}", s),
            MessageType::Success(s) => s.clone(),
            MessageType::Error(s) => s.clone(),
        };
        self.messages.push(Message {
            content,
            msg_type,
        });
    }

    pub fn handle_input(&mut self) -> bool {
        if let Event::Key(key) = event::read().unwrap() {
            match key.code {
                KeyCode::Enter => {
                    let input_text = self.input.lines().join("");
                    if !input_text.trim().is_empty() {
                        self.history.push(input_text.clone());
                        self.add_message(MessageType::User(input_text.clone()));
                        // Parse command here (placeholder)
                        self.add_message(MessageType::Success("Comando executado.".to_string()));
                        self.input = TextArea::default();
                        self.input.set_placeholder_text("Digite /comando...");
                        self.input.set_cursor_style(Style::default().fg(Color::Rgb(189, 147, 249)));
                    }
                }
                KeyCode::Esc => return false,
                KeyCode::Up => {
                    if !self.history.is_empty() {
                        let idx = self.history_index.unwrap_or(self.history.len());
                        if idx > 0 {
                            self.history_index = Some(idx - 1);
                            self.input = TextArea::from(self.history[idx - 1].clone().lines().collect::<Vec<_>>());
                        }
                    }
                }
                KeyCode::Down => {
                    if let Some(idx) = self.history_index {
                        if idx < self.history.len() - 1 {
                            self.history_index = Some(idx + 1);
                            self.input = TextArea::from(self.history[idx + 1].clone().lines().collect::<Vec<_>>());
                        } else {
                            self.history_index = None;
                            self.input = TextArea::default();
                            self.input.set_placeholder_text("Digite /comando...");
                        }
                    }
                }
                _ => {
                    self.input.input(key);
                }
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
    let header = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("┃", Style::default().fg(Color::Rgb(98, 114, 164))),
            Span::styled(" # Gerenciamento de Pacientes", Style::default().add_modifier(Modifier::BOLD)),
        ]),
        Line::from("Lista e detalhes de pacientes"),
    ])
    .block(Block::default().borders(Borders::NONE));
    frame.render_widget(header, chunks[0]);

    // Viewport
    let viewport_text: Vec<Line> = app.messages.iter().map(|msg| {
        let style = match msg.msg_type {
            MessageType::User(_) => Style::default().fg(Color::Rgb(189, 147, 249)),
            MessageType::Success(_) => Style::default().fg(Color::Rgb(80, 250, 123)),
            MessageType::Error(_) => Style::default().fg(Color::Rgb(255, 85, 85)),
        };
        Line::from(Span::styled(&msg.content, style))
    }).collect();
    let viewport = Paragraph::new(viewport_text)
        .wrap(Wrap { trim: false })
        .block(Block::default().borders(Borders::NONE));
    frame.render_widget(viewport, chunks[1]);

    // Divider
    let divider = Paragraph::new(Line::from(vec![
        Span::styled("▣ ", Style::default().fg(Color::Rgb(189, 147, 249))),
        Span::styled(&app.status, Style::default().fg(Color::Rgb(98, 114, 164))),
    ]))
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::NONE));
    frame.render_widget(divider, chunks[2]);

    // Input
    let input_block = Block::default()
        .borders(Borders::NONE)
        .title(Line::from(vec![
            Span::styled("┃ ", Style::default().fg(Color::Rgb(189, 147, 249))),
            Span::styled("List OpenCode Zen Pacientes Fast 1", Style::default().fg(Color::Rgb(98, 114, 164))),
        ]));
    app.input.set_block(input_block);
    frame.render_widget(&app.input, chunks[3]);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled(&app.current_dir, Style::default().fg(Color::Rgb(98, 114, 164))),
        Span::styled("                          tab switch mode  ctrl+p pacientes  • 1 LSP  /help", Style::default().fg(Color::Rgb(98, 114, 164))),
    ]))
    .block(Block::default().borders(Borders::NONE));
    frame.render_widget(footer, chunks[4]);
}

pub fn run_tui() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut terminal = ratatui::Terminal::new(CrosstermBackend::new(io::stdout()))?;
    crossterm::terminal::enable_raw_mode()?;
    crossterm::execute!(io::stdout(), crossterm::terminal::EnterAlternateScreen)?;

    let mut app = App::new();

    loop {
        terminal.draw(|frame| draw(frame, &mut app))?;
        if !app.handle_input() {
            break;
        }
    }

    crossterm::execute!(io::stdout(), crossterm::terminal::LeaveAlternateScreen)?;
    crossterm::terminal::disable_raw_mode()?;
    Ok(())
}