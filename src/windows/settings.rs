//! Read and write the portable Data/walk.ini file beside the executable.
use alice_walk::motion::Pace;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preference {
    Stars,
    Through,
    HideFull,
    LowPower,
    Pace(Pace),
    Opacity(u8),
    Size(u16),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub size: u16,
    pub pace: Pace,
    pub stars: bool,
    pub through: bool,
    pub opacity: u8,
    pub hide_full: bool,
    pub low: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            size: 128,
            pace: Pace::Normal,
            stars: true,
            through: false,
            opacity: 255,
            hide_full: true,
            low: false,
        }
    }
}
impl Settings {
    fn file() -> Option<PathBuf> {
        Some(
            std::env::current_exe()
                .ok()?
                .parent()?
                .join("Data")
                .join("walk.ini"),
        )
    }
    fn parse(s: &str) -> Self {
        let mut q = Self::default();
        for line in s.lines() {
            if let Some((k, v)) = line.split_once('=') {
                match k.trim() {
                    "size" => {
                        if let Ok(n) = v.trim().parse::<u16>() {
                            q.size = n.clamp(72, 240)
                        }
                    }
                    "opacity" => {
                        if let Ok(n) = v.trim().parse::<u8>() {
                            q.opacity = n.max(85)
                        }
                    }
                    "pace" => {
                        q.pace = match v.trim() {
                            "slow" => Pace::Quiet,
                            "fast" => Pace::Busy,
                            _ => Pace::Normal,
                        }
                    }
                    "stars" => q.stars = v.trim() != "0",
                    "through" => q.through = v.trim() == "1",
                    "hide_full" => q.hide_full = v.trim() != "0",
                    "low" => q.low = v.trim() == "1",
                    _ => {}
                }
            }
        }
        q
    }
    pub fn first_time() -> bool {
        Self::file().is_some_and(|p| !p.exists())
    }
    pub fn load() -> Self {
        Self::file()
            .and_then(|file| std::fs::read_to_string(file).ok())
            .map(|s| Self::parse(&s))
            .unwrap_or_default()
    }
    fn format(&self) -> String {
        let pace = match self.pace {
            Pace::Quiet => "slow",
            Pace::Normal => "normal",
            Pace::Busy => "fast",
        };
        format!(
            "size={}\npace={}\nopacity={}\nstars={}\nthrough={}\nhide_full={}\nlow={}\n",
            self.size,
            pace,
            self.opacity,
            self.stars as u8,
            self.through as u8,
            self.hide_full as u8,
            self.low as u8
        )
    }
    pub fn save(&self) -> bool {
        let Some(file) = Self::file() else {
            return false;
        };
        let dir = file.parent().unwrap();
        let temp = dir.join("walk.ini.new");
        std::fs::create_dir_all(dir)
            .and_then(|_| std::fs::write(&temp, self.format()))
            .and_then(|_| std::fs::rename(&temp, file))
            .is_ok()
    }
    pub fn apply(&mut self, change: Preference) {
        match change {
            Preference::Stars => self.stars = !self.stars,
            Preference::Through => self.through = !self.through,
            Preference::HideFull => self.hide_full = !self.hide_full,
            Preference::LowPower => self.low = !self.low,
            Preference::Pace(pace) => self.pace = pace,
            Preference::Opacity(opacity) => self.opacity = opacity.max(85),
            Preference::Size(size) => self.size = size.clamp(72, 240),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferences() {
        let mut p = Settings::parse("size=5000\npace=unknown\nopacity=0");
        assert_eq!(p.size, 240);
        assert_eq!(p.opacity, 85);
        for change in [
            Preference::Pace(Pace::Quiet),
            Preference::Pace(Pace::Normal),
            Preference::Pace(Pace::Busy),
            Preference::Through,
            Preference::HideFull,
            Preference::LowPower,
            Preference::Stars,
            Preference::Size(128),
            Preference::Opacity(255),
            Preference::Opacity(206),
            Preference::Opacity(147),
        ] {
            p.apply(change);
            assert_eq!(Settings::parse(&p.format()), p);
        }
    }
}
