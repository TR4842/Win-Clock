use std::fmt::Write as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontChoice {
    SegoeUiLight,
    SegoeUi,
    Arial,
    Consolas,
    Tahoma,
}

impl FontChoice {
    pub const ALL: [Self; 5] = [
        Self::SegoeUiLight,
        Self::SegoeUi,
        Self::Arial,
        Self::Consolas,
        Self::Tahoma,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::SegoeUiLight => "Segoe UI Light",
            Self::SegoeUi => "Segoe UI",
            Self::Arial => "Arial",
            Self::Consolas => "Consolas",
            Self::Tahoma => "Tahoma",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::SegoeUiLight => "segoe-ui-light",
            Self::SegoeUi => "segoe-ui",
            Self::Arial => "arial",
            Self::Consolas => "consolas",
            Self::Tahoma => "tahoma",
        }
    }

    fn from_key(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "segoe-ui-light" => Some(Self::SegoeUiLight),
            "segoe-ui" => Some(Self::SegoeUi),
            "arial" => Some(Self::Arial),
            "consolas" => Some(Self::Consolas),
            "tahoma" => Some(Self::Tahoma),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorizontalAlign {
    Center,
    Left,
    Right,
}

impl HorizontalAlign {
    pub const ALL: [Self; 3] = [Self::Center, Self::Left, Self::Right];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Center => "Center",
            Self::Left => "Left",
            Self::Right => "Right",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Center => "center",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    fn from_key(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "center" => Some(Self::Center),
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateFormat {
    Long,
    Short,
    Iso,
}

impl DateFormat {
    pub const ALL: [Self; 3] = [Self::Long, Self::Short, Self::Iso];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Long => "Long",
            Self::Short => "Short",
            Self::Iso => "ISO",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Long => "long",
            Self::Short => "short",
            Self::Iso => "iso",
        }
    }

    fn from_key(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "long" => Some(Self::Long),
            "short" => Some(Self::Short),
            "iso" => Some(Self::Iso),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub show_weekday: bool,
    pub show_date: bool,
    pub show_time: bool,
    pub use_24_hour_time: bool,
    pub show_seconds: bool,
    pub click_through: bool,
    pub hide_from_taskbar: bool,
    pub auto_start: bool,
    pub start_hidden: bool,
    pub font: FontChoice,
    pub font_size: u8,
    pub date_format: DateFormat,
    /// RGB color stored as 0xRRGGBB.
    pub color: u32,
    pub opacity: u8,
    pub horizontal_align: HorizontalAlign,
    /// Percentage of the monitor work area's height, measured from its top.
    pub vertical_position: u8,
    pub x_offset: i16,
    pub y_offset: i16,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            show_weekday: true,
            show_date: true,
            show_time: true,
            use_24_hour_time: false,
            show_seconds: false,
            click_through: true,
            hide_from_taskbar: true,
            auto_start: false,
            start_hidden: false,
            font: FontChoice::SegoeUiLight,
            font_size: 48,
            date_format: DateFormat::Long,
            color: 0x00_FF_FF_FF,
            opacity: 100,
            horizontal_align: HorizontalAlign::Center,
            vertical_position: 20,
            x_offset: 0,
            y_offset: 0,
        }
    }
}

impl Config {
    pub fn from_ini(input: &str) -> Self {
        let mut config = Self::default();

        for line in input.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim().to_ascii_lowercase();
            let value = value.trim();

            match key.as_str() {
                "show_weekday" => set_bool(&mut config.show_weekday, value),
                "show_date" => set_bool(&mut config.show_date, value),
                "show_time" => set_bool(&mut config.show_time, value),
                "use_24_hour_time" => set_bool(&mut config.use_24_hour_time, value),
                "show_seconds" => set_bool(&mut config.show_seconds, value),
                "click_through" => set_bool(&mut config.click_through, value),
                "hide_from_taskbar" => set_bool(&mut config.hide_from_taskbar, value),
                "auto_start" => set_bool(&mut config.auto_start, value),
                "start_hidden" => set_bool(&mut config.start_hidden, value),
                "font" => {
                    if let Some(font) = FontChoice::from_key(value) {
                        config.font = font;
                    }
                }
                "font_size" => {
                    if let Ok(size) = value.parse::<i32>() {
                        config.font_size = size.clamp(18, 96) as u8;
                    }
                }
                "date_format" => {
                    if let Some(format) = DateFormat::from_key(value) {
                        config.date_format = format;
                    }
                }
                "color" => {
                    if let Some(color) = parse_color(value) {
                        config.color = color;
                    }
                }
                "opacity" => {
                    if let Ok(opacity) = value.parse::<i32>() {
                        config.opacity = opacity.clamp(10, 100) as u8;
                    }
                }
                "horizontal_align" => {
                    if let Some(align) = HorizontalAlign::from_key(value) {
                        config.horizontal_align = align;
                    }
                }
                "vertical_position" => {
                    if let Ok(position) = value.parse::<i32>() {
                        config.vertical_position = position.clamp(0, 100) as u8;
                    }
                }
                "x_offset" => {
                    if let Ok(offset) = value.parse::<i32>() {
                        config.x_offset = offset.clamp(-2000, 2000) as i16;
                    }
                }
                "y_offset" => {
                    if let Ok(offset) = value.parse::<i32>() {
                        config.y_offset = offset.clamp(-2000, 2000) as i16;
                    }
                }
                _ => {}
            }
        }

        config
    }

    pub fn to_ini(&self) -> String {
        let mut output = String::from(
            "# Win Clock settings. Edit through the tray menu or the Settings window.\n\
             # Position values are relative to the primary monitor's work area.\n",
        );
        let _ = writeln!(output, "show_weekday={}", self.show_weekday);
        let _ = writeln!(output, "show_date={}", self.show_date);
        let _ = writeln!(output, "show_time={}", self.show_time);
        let _ = writeln!(output, "use_24_hour_time={}", self.use_24_hour_time);
        let _ = writeln!(output, "show_seconds={}", self.show_seconds);
        let _ = writeln!(output, "click_through={}", self.click_through);
        let _ = writeln!(output, "hide_from_taskbar={}", self.hide_from_taskbar);
        let _ = writeln!(output, "auto_start={}", self.auto_start);
        let _ = writeln!(output, "start_hidden={}", self.start_hidden);
        let _ = writeln!(output, "font={}", self.font.key());
        let _ = writeln!(output, "font_size={}", self.font_size);
        let _ = writeln!(output, "date_format={}", self.date_format.key());
        let _ = writeln!(output, "color=#{:06X}", self.color & 0x00FF_FFFF);
        let _ = writeln!(output, "opacity={}", self.opacity);
        let _ = writeln!(output, "horizontal_align={}", self.horizontal_align.key());
        let _ = writeln!(output, "vertical_position={}", self.vertical_position);
        let _ = writeln!(output, "x_offset={}", self.x_offset);
        let _ = writeln!(output, "y_offset={}", self.y_offset);
        output
    }
}

fn set_bool(slot: &mut bool, value: &str) {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "yes" | "1" | "on" => *slot = true,
        "false" | "no" | "0" | "off" => *slot = false,
        _ => {}
    }
}

fn parse_color(value: &str) -> Option<u32> {
    let digits = value.trim().strip_prefix('#').unwrap_or(value.trim());
    if digits.len() != 6 {
        return None;
    }
    u32::from_str_radix(digits, 16).ok().map(|rgb| rgb & 0x00FF_FFFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_lightweight_and_desktop_friendly() {
        let config = Config::default();
        assert!(config.click_through);
        assert!(config.hide_from_taskbar);
        assert_eq!(config.vertical_position, 20);
        assert_eq!(config.opacity, 100);
        assert!(!config.auto_start);
    }

    #[test]
    fn ini_round_trip_preserves_settings() {
        let config = Config {
            show_weekday: false,
            show_date: true,
            show_time: true,
            use_24_hour_time: true,
            show_seconds: true,
            click_through: false,
            hide_from_taskbar: false,
            auto_start: true,
            start_hidden: true,
            font: FontChoice::Consolas,
            font_size: 62,
            date_format: DateFormat::Iso,
            color: 0x12_AB_34,
            opacity: 73,
            horizontal_align: HorizontalAlign::Right,
            vertical_position: 44,
            x_offset: -125,
            y_offset: 37,
        };

        assert_eq!(Config::from_ini(&config.to_ini()), config);
    }

    #[test]
    fn invalid_and_out_of_range_values_are_safe() {
        let config = Config::from_ini(
            "font_size=999\nopacity=0\nvertical_position=-8\nx_offset=-9000\ncolor=not-a-color\nshow_date=maybe\nunknown_key=value\n",
        );
        assert_eq!(config.font_size, 96);
        assert_eq!(config.opacity, 10);
        assert_eq!(config.vertical_position, 0);
        assert_eq!(config.x_offset, -2000);
        assert_eq!(config.color, Config::default().color);
        assert!(config.show_date);
    }
}
