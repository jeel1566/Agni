use ratatui::style::{Color as RatatuiColor, Style as RatatuiStyle};
use ratatui::text::{Line, Span, Text};
use syntect::easy::HighlightLines;
use syntect::highlighting::ThemeSet;
use syntect::parsing::SyntaxSet;

pub struct OutputRenderer {
    ps: SyntaxSet,
    ts: ThemeSet,
}

impl OutputRenderer {
    pub fn new() -> Self {
        Self {
            ps: SyntaxSet::load_defaults_newlines(),
            ts: ThemeSet::load_defaults(),
        }
    }

    pub fn render_markdown(&self, content: &str, theme: &super::theme::Theme) -> Text<'static> {
        let mut lines = Vec::new();
        let parts: Vec<&str> = content.split("```").collect();

        for (i, part) in parts.iter().enumerate() {
            if i % 2 == 0 {
                // Text block
                for line in part.lines() {
                    lines.push(Line::from(Span::styled(
                        line.to_string(),
                        RatatuiStyle::default().fg(theme.text_primary),
                    )));
                }
            } else {
                // Code block
                let mut code_lines = part.lines();
                let lang = code_lines.next().unwrap_or("").trim();
                let code_content: Vec<&str> = code_lines.collect();

                let syntax = self
                    .ps
                    .find_syntax_by_token(lang)
                    .unwrap_or_else(|| self.ps.find_syntax_plain_text());

                let theme_name = "base16-ocean.dark";
                let sync_theme = &self.ts.themes[theme_name];
                let mut h = HighlightLines::new(syntax, sync_theme);

                lines.push(Line::from(Span::styled(
                    format!("--- {} ---", if lang.is_empty() { "code" } else { lang }),
                    RatatuiStyle::default().fg(theme.primary),
                )));

                for line in code_content {
                    let mut spans = Vec::new();
                    let line_with_nl = format!("{}\n", line);
                    if let Ok(ranges) = h.highlight_line(&line_with_nl, &self.ps) {
                        for (style, text) in ranges {
                            let clean_text = text.trim_end_matches('\n');
                            if !clean_text.is_empty() {
                                let fg = RatatuiColor::Rgb(
                                    style.foreground.r,
                                    style.foreground.g,
                                    style.foreground.b,
                                );
                                spans.push(Span::styled(
                                    clean_text.to_string(),
                                    RatatuiStyle::default().fg(fg),
                                ));
                            }
                        }
                    } else {
                        spans.push(Span::styled(
                            line.to_string(),
                            RatatuiStyle::default().fg(theme.text_muted),
                        ));
                    }
                    lines.push(Line::from(spans));
                }

                lines.push(Line::from(Span::styled(
                    "----------------",
                    RatatuiStyle::default().fg(theme.primary),
                )));
            }
        }

        Text::from(lines)
    }
}
