use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};

use crate::ui::app::App;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    
    // Layout: Header, Settings + About, Help
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),   // Header
            Constraint::Min(10),     // Content
            Constraint::Length(3),   // Help
        ])
        .split(area);

    render_header(frame, chunks[0]);
    render_content(frame, chunks[1], app);
    render_help(frame, chunks[2], app);
}

fn render_header(frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .title(" Settings & About ")
        .title_style(Style::default().fg(Color::Rgb(138, 43, 226)).bold())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(75, 0, 130)));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    let subtitle = Paragraph::new("Configuration and Credits")
        .style(Style::default().fg(Color::DarkGray));
    
    frame.render_widget(subtitle, inner);
}

fn render_content(frame: &mut Frame, area: Rect, app: &App) {
    // Split into two columns
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .split(area);
    
    render_settings(frame, columns[0], app);
    render_about(frame, columns[1], app);
}

fn render_settings(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(" Configuration ")
        .title_style(Style::default().fg(Color::Rgb(0, 191, 255)).bold())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    let model_name = app.current_model.as_deref().unwrap_or("None");
    let ollama_status = if app.ollama_running { "Running" } else { "Stopped" };
    let ollama_color = if app.ollama_running { Color::Green } else { Color::Yellow };
    
    let settings_text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("  Default Model:  ", Style::default().fg(Color::DarkGray)),
            Span::styled(model_name, Style::default().fg(Color::Rgb(0, 255, 127))),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Ollama Server:  ", Style::default().fg(Color::DarkGray)),
            Span::styled(ollama_status, Style::default().fg(ollama_color)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Ollama URL:     ", Style::default().fg(Color::DarkGray)),
            Span::styled("localhost:11434", Style::default().fg(Color::White)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Total Chats:    ", Style::default().fg(Color::DarkGray)),
            Span::styled(app.total_chats.to_string(), Style::default().fg(Color::White)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Models:         ", Style::default().fg(Color::DarkGray)),
            Span::styled(app.models.len().to_string(), Style::default().fg(Color::White)),
        ]),
    ];
    
    let para = Paragraph::new(settings_text);
    frame.render_widget(para, inner);
}

fn render_about(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(" About / Credits ")
        .title_style(Style::default().fg(Color::Rgb(255, 215, 0)).bold())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    // Create selectable items
    let items = [
        ("Developer", "Omer Tarik Yilmaz"),
        ("Nickname", "hsperus"),
        ("Email", "otarikyilmaz@gmail.com"),
    ];
    
    let mut lines: Vec<Line> = vec![
        Line::from(""),
        Line::from(Span::styled(
            "     CLAI - Command Line AI",
            Style::default().fg(Color::Rgb(138, 43, 226)).bold()
        )),
        Line::from(Span::styled(
            "     Local AI Chat Interface",
            Style::default().fg(Color::DarkGray).italic()
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  ─────────────────────────",
            Style::default().fg(Color::DarkGray)
        )),
        Line::from(""),
    ];
    
    for (i, (label, value)) in items.iter().enumerate() {
        let is_selected = app.settings_selected == i;
        let prefix = if is_selected { " > " } else { "   " };
        
        let style = if is_selected {
            Style::default().fg(Color::Rgb(0, 255, 127)).bold()
        } else {
            Style::default().fg(Color::White)
        };
        
        let label_style = if is_selected {
            Style::default().fg(Color::Rgb(0, 191, 255))
        } else {
            Style::default().fg(Color::DarkGray)
        };
        
        lines.push(Line::from(vec![
            Span::styled(prefix, style),
            Span::styled(format!("{}: ", label), label_style),
            Span::styled(*value, style),
        ]));
        
        // Add hint for email
        if i == 2 && is_selected {
            lines.push(Line::from(Span::styled(
                "     (Press Enter to copy)",
                Style::default().fg(Color::DarkGray).italic()
            )));
        }
    }
    
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  ─────────────────────────",
        Style::default().fg(Color::DarkGray)
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  Use Up/Down to navigate",
        Style::default().fg(Color::DarkGray)
    )));
    
    let para = Paragraph::new(lines);
    frame.render_widget(para, inner);
}

fn render_help(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::DarkGray));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    // Show clipboard message if exists
    if let Some(msg) = &app.clipboard_message {
        let success_msg = Paragraph::new(Span::styled(
            msg,
            Style::default().fg(Color::Green).bold()
        )).alignment(Alignment::Center);
        frame.render_widget(success_msg, inner);
        return;
    }
    
    let help = Line::from(vec![
        Span::styled("Up/Down", Style::default().fg(Color::Rgb(0, 191, 255))),
        Span::styled(": Navigate | ", Style::default().fg(Color::DarkGray)),
        Span::styled("Enter", Style::default().fg(Color::Rgb(0, 191, 255))),
        Span::styled(": Copy Email | ", Style::default().fg(Color::DarkGray)),
        Span::styled("Esc", Style::default().fg(Color::Rgb(0, 191, 255))),
        Span::styled(": Back", Style::default().fg(Color::DarkGray)),
    ]);
    
    let help_para = Paragraph::new(help).alignment(Alignment::Center);
    frame.render_widget(help_para, inner);
}
