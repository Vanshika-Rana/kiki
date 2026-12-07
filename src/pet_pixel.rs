use colored::{ColoredString, Colorize};
use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mood {
    Happy,
    Sad,
    Crying,
}

struct Palette {
    body: (u8, u8, u8),
    dark: (u8, u8, u8),
    light: (u8, u8, u8),
    tear: (u8, u8, u8),
}

const GREEN: Palette = Palette {
    body: (84, 190, 110),
    dark: (30, 100, 55),
    light: (150, 230, 160),
    tear: (200, 240, 255),
};
const RED: Palette = Palette {
    body: (226, 84, 56),
    dark: (120, 30, 25),
    light: (250, 140, 110),
    tear: (200, 240, 255),
};
const BLUE: Palette = Palette {
    body: (80, 130, 230),
    dark: (35, 60, 140),
    light: (150, 190, 255),
    tear: (225, 248, 255),
};

impl Mood {
    pub fn from_error_count(n: usize) -> Mood {
        match n {
            0 => Mood::Happy,
            1..=3 => Mood::Sad,
            _ => Mood::Crying,
        }
    }

    fn palette(&self) -> &'static Palette {
        match self {
            Mood::Happy => &GREEN,
            Mood::Sad => &RED,
            Mood::Crying => &BLUE,
        }
    }

    fn sprite(&self) -> &'static [&'static str] {
        match self {
            Mood::Happy => &HAPPY,
            Mood::Sad => &SAD,
            Mood::Crying => &CRYING,
        }
    }

    pub fn color(&self) -> Color {
        let (r, g, b) = self.palette().body;
        Color::Rgb(r, g, b)
    }

    pub fn art(&self) -> String {
        render(self.sprite(), self.palette())
    }

    pub fn art_lines(&self) -> Vec<Line<'static>> {
        let palette = self.palette();
        let rgb = |c: (u8, u8, u8)| Color::Rgb(c.0, c.1, c.2);
        self.sprite()
            .chunks(2)
            .map(|pair| {
                let top: Vec<char> = pair[0].chars().collect();
                let bottom: Vec<char> = match pair.get(1) {
                    Some(row) => row.chars().collect(),
                    None => vec!['.'; top.len()],
                };
                let spans: Vec<Span<'static>> = (0..top.len())
                    .map(
                        |i| match (color_of(top[i], palette), color_of(bottom[i], palette)) {
                            (Some(t), Some(b)) => {
                                Span::styled("▀", Style::default().fg(rgb(t)).bg(rgb(b)))
                            }
                            (Some(t), None) => Span::styled("▀", Style::default().fg(rgb(t))),
                            (None, Some(b)) => Span::styled("▄", Style::default().fg(rgb(b))),
                            (None, None) => Span::raw(" "),
                        },
                    )
                    .collect();
                Line::from(spans)
            })
            .collect()
    }

    pub fn line(&self) -> &'static str {
        match self {
            Mood::Happy => "All good! Kiki is so proud of you.",
            Mood::Sad => "Oh no... Kiki found an error. Don't worry, we'll fix it together.",
            Mood::Crying => {
                "Waaah... so many errors. Kiki is really sad. One at a time, you've got this."
            }
        }
    }

    pub fn paint(&self, text: &str) -> ColoredString {
        let (r, g, b) = self.palette().body;
        text.truecolor(r, g, b)
    }
}

fn color_of(c: char, p: &Palette) -> Option<(u8, u8, u8)> {
    match c {
        'R' => Some(p.body),
        'D' => Some(p.dark),
        'L' => Some(p.light),
        'B' => Some(p.tear),
        'W' => Some((255, 255, 255)),
        'K' => Some((25, 20, 30)),
        'P' => Some((255, 150, 150)),
        'Y' => Some((255, 214, 64)),
        _ => None,
    }
}

fn render(sprite: &[&str], palette: &Palette) -> String {
    let mut out = String::new();
    for pair in sprite.chunks(2) {
        let top: Vec<char> = pair[0].chars().collect();
        let bottom: Vec<char> = match pair.get(1) {
            Some(row) => row.chars().collect(),
            None => vec!['.'; top.len()],
        };
        for i in 0..top.len() {
            match (color_of(top[i], palette), color_of(bottom[i], palette)) {
                (Some(t), Some(b)) => out.push_str(
                    &"▀"
                        .truecolor(t.0, t.1, t.2)
                        .on_truecolor(b.0, b.1, b.2)
                        .to_string(),
                ),
                (Some(t), None) => out.push_str(&"▀".truecolor(t.0, t.1, t.2).to_string()),
                (None, Some(b)) => out.push_str(&"▄".truecolor(b.0, b.1, b.2).to_string()),
                (None, None) => out.push(' '),
            }
        }
        out.push('\n');
    }
    out
}

const HAPPY: [&str; 14] = [
    "..RR...Y...Y..RR..",
    ".RRRR.YYY..Y.RRRR.",
    ".RR.R..Y..YYYR.RR.",
    ".RRRR.Y....Y.RRRR.",
    "...RRRRRRRRRRRR...",
    "..RLLRRRRRRRRRRR..",
    "..RRKWRRRRRRKWRR..",
    "..RRKKRRRRRRKKRR..",
    "..RRKKRRRRRRKKRR..",
    "..RPPRRDRRDRRPPR..",
    "...RRRRRDDRRRRR...",
    "....RRRRRRRRRR....",
    "...RR.RR..RR.RR...",
    "...R..R....R..R...",
];

const SAD: [&str; 14] = [
    "..RR..........RR..",
    ".RRRR........RRRR.",
    ".RR.R........R.RR.",
    ".RRRR........RRRR.",
    "...RRRRRRRRRRRR...",
    "..RLLRRRRRRRRRRR..",
    "..RRKWRRRRRRKWRR..",
    "..RRKKRRRRRRKKRR..",
    "..RRKKRRRRRRKKRR..",
    "..RPPRRRDDRRRPPR..",
    "...RRRRDRRDRRRR...",
    "....RRRRRRRRRR....",
    "...RR.RR..RR.RR...",
    "...R..R....R..R...",
];

const CRYING: [&str; 14] = [
    "..RR..........RR..",
    ".RRRR........RRRR.",
    ".RR.R........R.RR.",
    ".RRRR........RRRR.",
    "...RRRRRRRRRRRR...",
    "..RLLRRRRRRRRRRR..",
    "..RRKWRRRRRRKWRR..",
    "..RRKKRRRRRRKKRR..",
    "..RRKKRRRRRRKKRR..",
    "..RBBRRRDDRRRBBR..",
    "...RBRRDRRDRRBR...",
    "....RRRRRRRRRR....",
    "...RR.RR..RR.RR...",
    "...R..R....R..R...",
];
