use crate::monitor::{MonitorResult, Status};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Row, Table},
    Frame,
};
use std::collections::HashMap;

/// Estado compartido de la interfaz: guarda el último resultado conocido
/// de cada target y el orden original en el que deben mostrarse.
pub struct AppState {
    pub results: HashMap<String, MonitorResult>,
    pub order: Vec<String>,
}

impl AppState {
    pub fn new(names: Vec<String>) -> Self {
        Self {
            results: HashMap::new(),
            order: names,
        }
    }

    /// Actualiza (o inserta) el resultado más reciente de un target.
    pub fn update(&mut self, result: MonitorResult) {
        if !self.order.contains(&result.name) {
            self.order.push(result.name.clone());
        }
        self.results.insert(result.name.clone(), result);
    }
}

pub fn draw(f: &mut Frame, state: &AppState) {
    let size = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(size);

    let total = state.order.len();
    let up = state
        .results
        .values()
        .filter(|r| r.status == Status::Success)
        .count();
    let down = total.saturating_sub(up);

    let header_text = format!(
        " net-pulse  |  {} objetivos  |  {} activos  |  {} caídos  |  'q' para salir ",
        total, up, down
    );
    let header_color = if down > 0 { Color::Yellow } else { Color::Cyan };

    let header = Paragraph::new(Line::from(vec![Span::styled(
        header_text,
        Style::default()
            .add_modifier(Modifier::BOLD)
            .fg(header_color),
    )]))
    .block(Block::default().borders(Borders::ALL).title("Estado general"));
    f.render_widget(header, chunks[0]);

    let rows: Vec<Row> = state
        .order
        .iter()
        .map(|name| build_row(name, state.results.get(name)))
        .collect();

    let widths = [
        Constraint::Length(18),
        Constraint::Length(28),
        Constraint::Length(6),
        Constraint::Length(9),
        Constraint::Length(10),
        Constraint::Length(7),
        Constraint::Min(12),
    ];

    let table = Table::new(rows, widths)
        .header(
            Row::new(vec![
                "Nombre", "Dirección", "Tipo", "Estado", "Latencia", "Código", "Mensaje",
            ])
            .style(Style::default().add_modifier(Modifier::BOLD)),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Objetivos monitoreados"),
        );

    f.render_widget(table, chunks[1]);
}

fn build_row<'a>(name: &'a str, result: Option<&MonitorResult>) -> Row<'a> {
    match result {
        Some(r) => {
            let (status_text, color) = match r.status {
                Status::Success => ("● UP", Color::Green),
                Status::Failed => ("● DOWN", Color::Red),
            };
            let latency = r
                .latency_ms
                .map(|l| format!("{} ms", l))
                .unwrap_or_else(|| "-".to_string());
            let code = r
                .http_code
                .map(|c| c.to_string())
                .unwrap_or_else(|| "-".to_string());

            Row::new(vec![
                r.name.clone(),
                r.address.clone(),
                r.target_type.to_string(),
                status_text.to_string(),
                latency,
                code,
                r.message.clone(),
            ])
            .style(Style::default().fg(color))
        }
        None => Row::new(vec![
            name.to_string(),
            "-".to_string(),
            "-".to_string(),
            "esperando...".to_string(),
            "-".to_string(),
            "-".to_string(),
            "-".to_string(),
        ])
        .style(Style::default().fg(Color::DarkGray)),
    }
}
