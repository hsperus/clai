pub mod app;
pub mod logo;
pub mod screens;

use app::{App, DownloadProgress};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Clear, Gauge, Paragraph},
    Frame,
};

pub fn render(frame: &mut Frame, app: &App) {
    match app.current_screen {
        screens::Screen::Home => screens::home::render(frame, app),
        screens::Screen::Chat => screens::chat::render(frame, app),
        screens::Screen::Models => screens::models::render(frame, app),
        screens::Screen::History => screens::history::render(frame, app),
        screens::Screen::Settings => screens::settings::render(frame, app),
    }
    
    if let Some(popup) = &app.download_popup {
        render_download_popup(frame, popup, app.animation_tick);
    }
    
    if let Some(dialog) = &app.confirm_dialog {
        render_confirm_dialog(frame, dialog);
    }
}

fn render_download_popup(frame: &mut Frame, popup: &DownloadProgress, tick: usize) {
    let area = frame.area();
    
    let popup_width = 50.min(area.width.saturating_sub(4));
    let popup_height = 8;
    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(popup_height)) / 2;
    
    let popup_area = Rect::new(x, y, popup_width, popup_height);
    
    frame.render_widget(Clear, popup_area);
    
    let block = Block::default()
        .title(" Downloading Model ")
        .title_style(Style::default().fg(Color::Rgb(0, 191, 255)).bold())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(138, 43, 226)));
    
    let inner = block.inner(popup_area);
    frame.render_widget(block, popup_area);
    
    let model_line = Paragraph::new(Line::from(vec![
        Span::styled("Model: ", Style::default().fg(Color::DarkGray)),
        Span::styled(&popup.model_name, Style::default().fg(Color::White).bold()),
    ]));
    frame.render_widget(model_line, Rect::new(inner.x, inner.y, inner.width, 1));
    
    let status_color = if popup.status.contains("complete") {
        Color::Green
    } else if popup.status.contains("Error") {
        Color::Red
    } else {
        Color::Yellow
    };
    
    let animated_status = if !popup.status.contains("complete") && !popup.status.contains("Error") {
        let dots = match (tick / 5) % 4 {
            0 => "   ",
            1 => ".  ",
            2 => ".. ",
            _ => "...",
        };
        format!("{}{}", popup.status, dots)
    } else {
        popup.status.clone()
    };
    
    let status_line = Paragraph::new(Span::styled(&animated_status, Style::default().fg(status_color)));
    frame.render_widget(status_line, Rect::new(inner.x, inner.y + 2, inner.width, 1));
    
    let progress = if popup.total > 0 {
        (popup.completed as f64 / popup.total as f64 * 100.0) as u16
    } else if popup.status.contains("complete") {
        100
    } else {
        ((tick / 3) % 100) as u16
    };
    
    let gauge = Gauge::default()
        .block(Block::default())
        .gauge_style(Style::default().fg(Color::Rgb(0, 255, 127)))
        .percent(progress.min(100));
    frame.render_widget(gauge, Rect::new(inner.x, inner.y + 4, inner.width, 1));
    
    if popup.status.contains("complete") || popup.status.contains("Error") {
        let help = Paragraph::new(Span::styled(
            "Press Enter to close",
            Style::default().fg(Color::DarkGray)
        )).alignment(Alignment::Center);
        frame.render_widget(help, Rect::new(inner.x, inner.y + 5, inner.width, 1));
    }
}

fn render_confirm_dialog(frame: &mut Frame, dialog: &app::ConfirmDialog) {
    let area = frame.area();
    
    let dialog_width = 50.min(area.width.saturating_sub(4));
    let dialog_height = 5;
    let x = (area.width.saturating_sub(dialog_width)) / 2;
    let y = (area.height.saturating_sub(dialog_height)) / 2;
    
    let dialog_area = Rect::new(x, y, dialog_width, dialog_height);
    
    frame.render_widget(Clear, dialog_area);
    
    let block = Block::default()
        .title(" Confirm ")
        .title_style(Style::default().fg(Color::Yellow).bold())
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));
    
    let inner = block.inner(dialog_area);
    frame.render_widget(block, dialog_area);
    
    let content = vec![
        Line::from(Span::styled(&dialog.message, Style::default().fg(Color::White))),
        Line::from(""),
        Line::from(vec![
            Span::styled("y", Style::default().fg(Color::Green).bold()),
            Span::styled(": Yes | ", Style::default().fg(Color::DarkGray)),
            Span::styled("n", Style::default().fg(Color::Red).bold()),
            Span::styled(": No", Style::default().fg(Color::DarkGray)),
        ]),
    ];
    
    let para = Paragraph::new(content).alignment(Alignment::Center);
    frame.render_widget(para, inner);
}
