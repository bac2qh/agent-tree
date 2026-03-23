use ratatui::style::Color;

/// Catppuccin Frappe color palette
#[allow(dead_code)]
pub struct CatppuccinFrappe;

#[allow(dead_code)]
impl CatppuccinFrappe {
    pub const BASE: Color = Color::Rgb(48, 52, 70);
    pub const TEXT: Color = Color::Rgb(198, 208, 245);
    pub const SUBTEXT1: Color = Color::Rgb(181, 191, 226);
    pub const SUBTEXT0: Color = Color::Rgb(165, 173, 203);
    pub const SURFACE2: Color = Color::Rgb(87, 96, 134);
    pub const SURFACE1: Color = Color::Rgb(73, 77, 100);
    pub const SURFACE0: Color = Color::Rgb(54, 58, 79);
    pub const OVERLAY0: Color = Color::Rgb(115, 121, 148);
    pub const LAVENDER: Color = Color::Rgb(186, 187, 241);
    pub const BLUE: Color = Color::Rgb(140, 170, 238);
    pub const SAPPHIRE: Color = Color::Rgb(133, 193, 220);
    pub const TEAL: Color = Color::Rgb(129, 200, 190);
    pub const GREEN: Color = Color::Rgb(166, 209, 137);
    pub const YELLOW: Color = Color::Rgb(229, 200, 144);
    pub const PEACH: Color = Color::Rgb(239, 159, 118);
    pub const RED: Color = Color::Rgb(231, 130, 132);
    pub const MAUVE: Color = Color::Rgb(202, 158, 230);
    pub const PINK: Color = Color::Rgb(244, 184, 228);

    pub const SELECTED_BG: Color = Color::Rgb(65, 72, 104);
    pub const BORDER: Color = Self::SURFACE2;
}
