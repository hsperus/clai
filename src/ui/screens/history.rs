use ratatui::{
    prelude::*,
    widgets::{Block, Borders, List, ListItem, Paragraph},
};

use crate::ui::app::App;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    
    // Layout: Header, History list, Help
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),   // Header
            Constraint::Min(10),     // History list
            Constraint::Length(3),   // Help
        ])
        .split(area);

    render_header(frame, chunks[0]);
    render_history_list(frame, chunks[1], app);
    render_help(frame, chunks[2]);
}

fn render_header(frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .title(" Chat History ")
        .title_style(Style::default().fg(Color::Rgb(138, 43, 226)).bold())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(75, 0, 130)));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    let subtitle = Paragraph::new("Resume your previous conversations")
        .style(Style::default().fg(Color::DarkGray));
    
    frame.render_widget(subtitle, inner);
}

fn render_history_list(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(" Conversations ")
        .title_style(Style::default().fg(Color::Rgb(0, 191, 255)))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    if app.conversations.is_empty() {
        let empty_msg = Paragraph::new("No conversations yet. Start a new chat!")
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        
        let centered = Rect::new(inner.x, inner.y + inner.height / 2, inner.width, 1);
        frame.render_widget(empty_msg, centered);
        return;
    }
    
    let items: Vec<ListItem> = app.conversations
        .iter()
        .enumerate()
        .map(|(i, conv)| {
            let is_selected = i == app.history_selected;
            
            let prefix = if is_selected { "> " } else { "  " };
            
            let style = if is_selected {
                Style::default().fg(Color::Rgb(0, 255, 127)).bold()
            } else {
                Style::default().fg(Color::Gray)
            };
            
            let model_style = Style::default().fg(Color::Rgb(138, 43, 226));
            let date_style = Style::default().fg(Color::DarkGray);
            
            // Truncate title if too long
            let max_title_len = 40;
            let title = if conv.title.len() > max_title_len {
                format!("{}...", &conv.title[..max_title_len])
            } else {
                conv.title.clone()
            };
            
            ListItem::new(Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(title, style),
                Span::raw("  "),
                Span::styled(format!("[{}]", conv.model), model_style),
                Span::raw("  "),
                Span::styled(format!("{} msgs | {}", conv.message_count, conv.updated_at), date_style),
            ]))
        })
        .collect();
    
    let list = List::new(items);
    frame.render_widget(list, inner);
}

fn render_help(frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::DarkGray));
    
    let inner = block.inner(area);
    frame.render_widget(block, area);
    
    let help = Line::from(vec![
        Span::styled("Enter", Style::default().fg(Color::Rgb(0, 191, 255))),
        Span::styled(": Resume | ", Style::default().fg(Color::DarkGray)),
        Span::styled("d", Style::default().fg(Color::Rgb(0, 191, 255))),
        Span::styled(": Delete | ", Style::default().fg(Color::DarkGray)),
        Span::styled("Up/Down", Style::default().fg(Color::Rgb(0, 191, 255))),
        Span::styled(": Navigate | ", Style::default().fg(Color::DarkGray)),
        Span::styled("Esc", Style::default().fg(Color::Rgb(0, 191, 255))),
        Span::styled(": Back", Style::default().fg(Color::DarkGray)),
    ]);
    
    let help_para = Paragraph::new(help).alignment(Alignment::Center);
    frame.render_widget(help_para, inner);
}
