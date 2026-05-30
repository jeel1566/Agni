use ratatui::style::Color;

pub struct Theme {
    pub bg: Color,
    pub surface: Color,
    pub surface_elevated: Color,
    pub primary: Color,
    pub secondary: Color,
    pub tertiary: Color,
    pub text_primary: Color,
    pub text_muted: Color,
    pub success: Color,
    pub error: Color,
    pub info: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            bg: Color::Rgb(15, 10, 8),               // Charcoal with warm undertone
            surface: Color::Rgb(26, 15, 15),          // Dark maroon-black
            surface_elevated: Color::Rgb(45, 21, 21), // Deep maroon
            primary: Color::Rgb(245, 158, 11),        // Saffron Gold (Primary Accent)
            secondary: Color::Rgb(123, 24, 24),       // Indian Maroon (Secondary Accent)
            tertiary: Color::Rgb(234, 88, 12),        // Ember Orange
            text_primary: Color::Rgb(245, 230, 211),  // Warm Cream
            text_muted: Color::Rgb(168, 136, 122),    // Dusty Rose
            success: Color::Rgb(132, 204, 22),        // Warm Olive
            error: Color::Rgb(220, 38, 38),           // Crimson
            info: Color::Rgb(217, 119, 6),            // Amber
        }
    }
}
