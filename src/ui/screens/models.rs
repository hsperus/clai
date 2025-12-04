use ratatui::{
    prelude::*,
    widgets::{Block, Borders, List, ListItem, Paragraph},
};

use crate::ui::app::App;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    
    // Layout: Header, Model list, Help
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),   // Header
            Constraint::Min(10),     // Model list
            Constraint::Length(5),   // Help + Status
        ])
        .split(area);

    render_header(frame, chunks[0], app);
    render_model_list(frame, chunks[1], app);
    render_help(frame, chunks[2], app);
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let title = if app.show_recommended {
        " Model Manager - Recommended for Low-Spec PCs "
    } else {
        " Model Manager - Installed Models "
    };
    
    let block = Block::default()
        .title(title)
        .title_style(Style::default().fg(Color::Rgb(138, 43, 226)).bold())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(75, 0, 130)));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    // Left side: subtitle
    let subtitle = if app.show_recommended {
        "Press Tab to view installed models"
    } else {
        "Press Tab to view recommended models"
    };
    
    let para = Paragraph::new(subtitle)
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(para, Rect::new(inner.x, inner.y, inner.width / 2, 1));
    
    // Right side: Ollama status - show both installed and running
    let (status_text, status_style) = if !app.ollama_installed {
        ("Ollama: NOT INSTALLED (press 's')", Style::default().fg(Color::Red).bold())
    } else if app.ollama_running {
        ("Ollama: RUNNING", Style::default().fg(Color::Green).bold())
    } else {
        ("Ollama: STOPPED (press 's' to start)", Style::default().fg(Color::Yellow).bold())
    };
    
    let status = Paragraph::new(status_text)
        .style(status_style)
        .alignment(Alignment::Right);
    frame.render_widget(status, Rect::new(inner.x, inner.y, inner.width, 1));
}

fn render_model_list(frame: &mut Frame, area: Rect, app: &App) {
    // Check if in pull input mode
    if app.pull_mode {
        render_pull_input(frame, area, app);
        return;
    }
    
    if app.show_recommended {
        render_recommended_list(frame, area, app);
    } else {
        render_installed_list(frame, area, app);
    }
}

fn render_pull_input(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(" Pull New Model ")
        .title_style(Style::default().fg(Color::Rgb(0, 255, 127)))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(75, 0, 130)));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    let text = vec![
        Line::from(""),
        Line::from(Span::styled(
            "Enter model name to pull from Ollama registry:",
            Style::default().fg(Color::White)
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("> ", Style::default().fg(Color::Rgb(0, 255, 127))),
            Span::styled(&app.pull_input, Style::default().fg(Color::White)),
            Span::styled("_", Style::default().fg(Color::White)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Examples: llama3.2, mistral, phi3:mini, tinyllama",
            Style::default().fg(Color::DarkGray)
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("Enter", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Pull | ", Style::default().fg(Color::DarkGray)),
            Span::styled("Esc", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Cancel", Style::default().fg(Color::DarkGray)),
        ]),
    ];
    
    let para = Paragraph::new(text).alignment(Alignment::Center);
    frame.render_widget(para, inner);
}

fn render_recommended_list(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(" Recommended Models (Low RAM) ")
        .title_style(Style::default().fg(Color::Rgb(0, 191, 255)))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    let items: Vec<ListItem> = app.recommended_models
        .iter()
        .enumerate()
        .map(|(i, model)| {
            let is_selected = i == app.recommended_selected;
            let is_installed = app.models.iter().any(|m| m.starts_with(model.name));
            
            let prefix = if is_selected { "> " } else { "  " };
            let suffix = if is_installed { " [installed]" } else { "" };
            
            let style = if is_selected {
                Style::default().fg(Color::Rgb(0, 255, 127)).bold()
            } else if is_installed {
                Style::default().fg(Color::Rgb(138, 43, 226))
            } else {
                Style::default().fg(Color::Gray)
            };
            
            let info_style = Style::default().fg(Color::DarkGray);
            let size_style = Style::default().fg(Color::Yellow);
            
            ListItem::new(Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(model.name, style),
                Span::styled(suffix, Style::default().fg(Color::Green)),
                Span::raw("  "),
                Span::styled(format!("[{}]", model.size), size_style),
                Span::styled(format!(" RAM: {} | {}", model.ram_required, model.description), info_style),
            ]))
        })
        .collect();
    
    let list = List::new(items);
    frame.render_widget(list, inner);
}

fn render_installed_list(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(" Installed Models ")
        .title_style(Style::default().fg(Color::Rgb(0, 191, 255)))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    if app.models.is_empty() {
        let empty_msg = Paragraph::new("No models installed. Press Tab to see recommended models, or 'p' to pull a new model.")
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        
        let centered = Rect::new(inner.x, inner.y + inner.height / 2, inner.width, 2);
        frame.render_widget(empty_msg, centered);
        return;
    }
    
    let items: Vec<ListItem> = app.models
        .iter()
        .enumerate()
        .map(|(i, model)| {
            let is_selected = i == app.models_selected;
            let is_active = app.current_model.as_ref() == Some(model);
            
            let prefix = if is_selected { "> " } else { "  " };
            let suffix = if is_active { " [active]" } else { "" };
            
            let style = if is_selected {
                Style::default().fg(Color::Rgb(0, 255, 127)).bold()
            } else if is_active {
                Style::default().fg(Color::Rgb(138, 43, 226))
            } else {
                Style::default().fg(Color::Gray)
            };
            
            ListItem::new(Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(model.clone(), style),
                Span::styled(suffix, Style::default().fg(Color::Yellow)),
            ]))
        })
        .collect();
    
    let list = List::new(items);
    frame.render_widget(list, inner);
}

fn render_help(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::DarkGray));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    // Status message
    if let Some(status) = &app.pull_status {
        let status_style = if status.contains("Error") {
            Style::default().fg(Color::Red)
        } else if status.contains("Successfully") || status.contains("Active") {
            Style::default().fg(Color::Green)
        } else {
            Style::default().fg(Color::Yellow)
        };
        
        let status_para = Paragraph::new(status.as_str())
            .style(status_style)
            .alignment(Alignment::Center);
        frame.render_widget(status_para, Rect::new(inner.x, inner.y, inner.width, 1));
    }
    
    // Help line
    let help = if app.show_recommended {
        Line::from(vec![
            Span::styled("Enter", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Pull | ", Style::default().fg(Color::DarkGray)),
            Span::styled("Tab", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Installed | ", Style::default().fg(Color::DarkGray)),
            Span::styled("p", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Custom | ", Style::default().fg(Color::DarkGray)),
            Span::styled("s", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Start Ollama | ", Style::default().fg(Color::DarkGray)),
            Span::styled("Esc", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Back", Style::default().fg(Color::DarkGray)),
        ])
    } else {
        Line::from(vec![
            Span::styled("Enter", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Select | ", Style::default().fg(Color::DarkGray)),
            Span::styled("d", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Del | ", Style::default().fg(Color::DarkGray)),
            Span::styled("Tab", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Rec | ", Style::default().fg(Color::DarkGray)),
            Span::styled("p", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Pull | ", Style::default().fg(Color::DarkGray)),
            Span::styled("s", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Start | ", Style::default().fg(Color::DarkGray)),
            Span::styled("r", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Refresh | ", Style::default().fg(Color::DarkGray)),
            Span::styled("Esc", Style::default().fg(Color::Rgb(0, 191, 255))),
            Span::styled(": Back", Style::default().fg(Color::DarkGray)),
        ])
    };
    
    let help_para = Paragraph::new(help).alignment(Alignment::Center);
    frame.render_widget(help_para, Rect::new(inner.x, inner.y + 2, inner.width, 1));
}
