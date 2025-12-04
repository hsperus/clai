use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
};

use crate::ui::app::App;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    
    // Layout: Header, Messages, Input
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),   // Header
            Constraint::Min(10),     // Messages
            Constraint::Length(4),   // Input
        ])
        .split(area);

    render_header(frame, chunks[0], app);
    render_messages(frame, chunks[1], app);
    render_input(frame, chunks[2], app);
    
    // Render model selector popup on top if open
    if app.model_selector_open {
        render_model_selector(frame, app);
    }
}

fn render_model_selector(frame: &mut Frame, app: &App) {
    let area = frame.area();
    
    // Calculate popup size
    let popup_width = 40.min(area.width.saturating_sub(4));
    let popup_height = (app.models.len() as u16 + 2).min(15).max(5);
    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(popup_height)) / 2;
    
    let popup_area = Rect::new(x, y, popup_width, popup_height);
    
    // Clear background
    frame.render_widget(Clear, popup_area);
    
    // Popup block
    let block = Block::default()
        .title(" Select Model ")
        .title_style(Style::default().fg(Color::Rgb(138, 43, 226)).bold())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(0, 191, 255)));
    
    let inner = block.inner(popup_area);
    frame.render_widget(block, popup_area);
    
    // Model list
    if app.models.is_empty() {
        let msg = Paragraph::new("No models installed")
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        frame.render_widget(msg, inner);
    } else {
        let items: Vec<ListItem> = app.models.iter()
            .enumerate()
            .map(|(i, model)| {
                let is_current = app.current_model.as_ref().map(|m| m == model).unwrap_or(false);
                let prefix = if is_current { "* " } else { "  " };
                let style = if i == app.model_selector_index {
                    Style::default().fg(Color::Rgb(0, 255, 127)).bold().reversed()
                } else if is_current {
                    Style::default().fg(Color::Rgb(0, 191, 255))
                } else {
                    Style::default().fg(Color::White)
                };
                ListItem::new(format!("{}{}", prefix, model)).style(style)
            })
            .collect();
        
        let list = List::new(items);
        
        let mut state = ListState::default();
        state.select(Some(app.model_selector_index));
        
        frame.render_stateful_widget(list, inner, &mut state);
    }
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let model_name = app.current_model.as_deref().unwrap_or("No model selected");
    let title = format!(" Chat - {} ", model_name);
    
    let block = Block::default()
        .title(title)
        .title_style(Style::default().fg(Color::Rgb(138, 43, 226)).bold())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(75, 0, 130)));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    // Status indicator with animation
    let status = if app.is_generating {
        // Animated dots
        let dots = match (app.animation_tick / 5) % 4 {
            0 => "   ",
            1 => ".  ",
            2 => ".. ",
            _ => "...",
        };
        Span::styled(format!("Generating{}", dots), Style::default().fg(Color::Yellow))
    } else {
        Span::styled("Ready", Style::default().fg(Color::Green))
    };
    
    let status_para = Paragraph::new(status).alignment(Alignment::Right);
    frame.render_widget(status_para, Rect::new(inner.x, inner.y, inner.width, 1));
}

fn render_messages(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::LEFT | Borders::RIGHT)
        .border_style(Style::default().fg(Color::DarkGray));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    if app.messages.is_empty() && !app.is_generating {
        let empty_msg = Paragraph::new("Start typing to begin the conversation...")
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true });
        
        let centered = Rect::new(inner.x, inner.y + inner.height / 2, inner.width, 1);
        frame.render_widget(empty_msg, centered);
        return;
    }
    
    // Render messages with distinct styles
    let mut lines: Vec<Line> = Vec::new();
    
    for msg in &app.messages {
        match msg.role.as_str() {
            "user" => {
                // User message - cyan with > prefix
                lines.push(Line::from(vec![
                    Span::styled("> ", Style::default().fg(Color::Rgb(100, 100, 100))),
                    Span::styled(&msg.content, Style::default().fg(Color::Rgb(0, 191, 255))),
                ]));
            }
            "assistant" => {
                // AI message - green with prefix
                lines.push(Line::from(Span::styled(
                    "AI:",
                    Style::default().fg(Color::Rgb(0, 255, 127)).bold()
                )));
                for content_line in msg.content.lines() {
                    lines.push(Line::from(Span::styled(
                        content_line,
                        Style::default().fg(Color::Rgb(200, 255, 200)),
                    )));
                }
            }
            "system" => {
                // System/error message - yellow
                lines.push(Line::from(Span::styled(
                    format!("[System] {}", msg.content),
                    Style::default().fg(Color::Yellow),
                )));
            }
            _ => {}
        }
        lines.push(Line::from("")); // Empty line between messages
    }
    
    // Add generating indicator with animated dots
    if app.is_generating {
        let dots = match (app.animation_tick / 5) % 4 {
            0 => "   ",
            1 => ".  ",
            2 => ".. ",
            _ => "...",
        };
        lines.push(Line::from(Span::styled(
            format!("AI: Thinking{}", dots),
            Style::default().fg(Color::Yellow).italic()
        )));
    }
    
    // Calculate scroll - auto scroll to bottom unless user scrolled up
    let visible_lines = inner.height as usize;
    let total_lines = lines.len();
    
    // Base offset (scroll to bottom)
    let base_offset = total_lines.saturating_sub(visible_lines);
    
    // Apply manual scroll offset (user scrolling up)
    let offset = base_offset.saturating_sub(app.chat_scroll);
    
    let para = Paragraph::new(lines)
        .scroll((offset as u16, 0))
        .wrap(Wrap { trim: true });
    
    frame.render_widget(para, inner);
}

fn render_input(frame: &mut Frame, area: Rect, app: &App) {
    let input_title = if app.is_generating {
        " Input (waiting for AI...) "
    } else {
        " Input "
    };
    
    let block = Block::default()
        .title(input_title)
        .title_style(Style::default().fg(Color::Rgb(0, 191, 255)))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(75, 0, 130)));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    // Input text with cursor
    let input_text = format!("{}_", app.input);
    let input = Paragraph::new(input_text)
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: false });
    
    frame.render_widget(input, inner);
    
    // Help text
    let help = Paragraph::new("Enter: Send | Tab: Switch Model | Esc: Back")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Right);
    
    let help_area = Rect::new(
        area.x + area.width.saturating_sub(48),
        area.y,
        47,
        1,
    );
    frame.render_widget(help, help_area);
}
