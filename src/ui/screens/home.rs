use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};

use crate::ui::app::App;
use crate::ui::logo::{LOGO, get_logo_color};

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    
    // Main layout: Logo, Menu, Status bar
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),   // Logo
            Constraint::Min(10),     // Menu
            Constraint::Length(3),   // Status bar
        ])
        .split(area);

    // Render colorful logo
    render_logo(frame, chunks[0]);
    
    // Render menu
    render_menu(frame, chunks[1], app);
    
    // Render status bar
    render_status_bar(frame, chunks[2], app);
}

fn render_logo(frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .borders(Borders::NONE);
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    // Center the logo
    let logo_width = LOGO[0].chars().count() as u16;
    let x_offset = (inner.width.saturating_sub(logo_width)) / 2;
    let y_offset = 1;
    
    for (i, line) in LOGO.iter().enumerate() {
        let y = inner.y + y_offset + i as u16;
        if y >= inner.y + inner.height {
            break;
        }
        
        // Render each character with gradient color
        let chars: Vec<char> = line.chars().collect();
        let total_chars = chars.len();
        
        for (j, ch) in chars.iter().enumerate() {
            if *ch == ' ' {
                continue;
            }
            let x = inner.x + x_offset + j as u16;
            if x >= inner.x + inner.width {
                break;
            }
            
            let color = get_logo_color(j, total_chars);
            let span = Span::styled(ch.to_string(), Style::default().fg(color).bold());
            let para = Paragraph::new(span);
            
            frame.render_widget(para, Rect::new(x, y, 1, 1));
        }
    }
}

fn render_menu(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    let menu_items = [
        ("1", "New Chat", "Start a new conversation"),
        ("2", "Chat History", "Resume previous conversations"),
        ("3", "Model Manager", "Download and manage models"),
        ("4", "Settings", "Configure CLAI"),
        ("Q", "Quit", "Exit the application"),
    ];
    
    let menu_start_y = inner.y + 1;
    let menu_x = inner.x + 4;
    
    for (i, (key, title, desc)) in menu_items.iter().enumerate() {
        let y = menu_start_y + (i as u16 * 2);
        if y >= inner.y + inner.height {
            break;
        }
        
        let is_selected = app.home_selected == i;
        
        // Key indicator
        let key_style = if is_selected {
            Style::default().fg(Color::Rgb(0, 255, 127)).bold()
        } else {
            Style::default().fg(Color::Rgb(138, 43, 226))
        };
        
        // Title
        let title_style = if is_selected {
            Style::default().fg(Color::White).bold()
        } else {
            Style::default().fg(Color::Gray)
        };
        
        // Description
        let desc_style = Style::default().fg(Color::DarkGray);
        
        // Selection indicator
        let indicator = if is_selected { "> " } else { "  " };
        let indicator_style = Style::default().fg(Color::Rgb(0, 255, 127));
        
        let line = Line::from(vec![
            Span::styled(indicator, indicator_style),
            Span::styled(format!("[{}] ", key), key_style),
            Span::styled(*title, title_style),
            Span::styled(format!("  - {}", desc), desc_style),
        ]);
        
        let para = Paragraph::new(line);
        frame.render_widget(para, Rect::new(menu_x, y, inner.width - 8, 1));
    }
    
    // Help text at bottom
    let help_y = inner.y + inner.height - 2;
    let help_text = Line::from(vec![
        Span::styled("Navigate: ", Style::default().fg(Color::DarkGray)),
        Span::styled("Up/Down or j/k", Style::default().fg(Color::Rgb(0, 191, 255))),
        Span::styled(" | Select: ", Style::default().fg(Color::DarkGray)),
        Span::styled("Enter", Style::default().fg(Color::Rgb(0, 191, 255))),
        Span::styled(" | Quick: ", Style::default().fg(Color::DarkGray)),
        Span::styled("1-4, Q", Style::default().fg(Color::Rgb(0, 191, 255))),
    ]);
    let help_para = Paragraph::new(help_text);
    frame.render_widget(help_para, Rect::new(menu_x, help_y, inner.width - 8, 1));
}

fn render_status_bar(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::DarkGray));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    // Status info on the right
    let model_name = app.current_model.as_deref().unwrap_or("No model");
    let chat_count = app.total_chats;
    
    let status_text = format!("{} | {} chats", model_name, chat_count);
    let status_width = status_text.len() as u16;
    
    let status = Paragraph::new(status_text)
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Right);
    
    let status_area = Rect::new(
        inner.x + inner.width.saturating_sub(status_width + 2),
        inner.y,
        status_width + 2,
        1,
    );
    
    frame.render_widget(status, status_area);
}
