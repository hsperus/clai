use ratatui::style::Color;

pub const LOGO: &[&str] = &[
    r"  ██████╗██╗      █████╗ ██╗",
    r" ██╔════╝██║     ██╔══██╗██║",
    r" ██║     ██║     ███████║██║",
    r" ██║     ██║     ██╔══██║██║",
    r" ╚██████╗███████╗██║  ██║██║",
    r"  ╚═════╝╚══════╝╚═╝  ╚═╝╚═╝",
];

pub const LOGO_COLORS: &[Color] = &[
    Color::Rgb(138, 43, 226),
    Color::Rgb(75, 0, 130),
    Color::Rgb(0, 191, 255),
    Color::Rgb(0, 255, 127),
];

pub fn get_logo_color(char_index: usize, total_chars: usize) -> Color {
    if total_chars == 0 {
        return LOGO_COLORS[0];
    }
    
    let section = (char_index * LOGO_COLORS.len()) / total_chars;
    let section = section.min(LOGO_COLORS.len() - 1);
    
    LOGO_COLORS[section]
}
