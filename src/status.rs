//! Estado mostrado na bandeja.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    NotFound,
    /// Mouse em repouso, com o último valor conhecido.
    Asleep(Option<u8>),
    Active { percent: u8, charging: bool, millivolts: u16, wired: bool },
}

/// `3528` → `3,53 V`
fn volts(millivolts: u16) -> String {
    let centivolts = (u32::from(millivolts) + 5) / 10;
    format!("{},{:02} V", centivolts / 100, centivolts % 100)
}

impl Status {
    pub fn percent(self) -> Option<u8> {
        match self {
            Self::NotFound => None,
            Self::Asleep(last) => last,
            Self::Active { percent, .. } => Some(percent),
        }
    }

    pub fn charging(self) -> bool {
        matches!(self, Self::Active { charging: true, .. })
    }

    /// O Windows limita o tooltip a 127 caracteres.
    pub fn tooltip(self) -> String {
        match self {
            Self::NotFound => "Scyrox: não encontrado".into(),
            Self::Asleep(None) => "Scyrox: em repouso".into(),
            Self::Asleep(Some(percent)) => format!("Scyrox: {percent}% (em repouso)"),
            Self::Active { percent, charging, millivolts, wired } => {
                let state = if charging { " (carregando)" } else { "" };
                let link = if wired { "cabo" } else { "receptor" };
                let voltage = if millivolts > 0 { format!("{} · ", volts(millivolts)) } else { String::new() };
                format!("Scyrox: {percent}%{state}\n{voltage}{link}")
            }
        }
    }

    /// Para testes visuais: `72`, `72,carregando`, `repouso` ou `ausente`.
    pub fn simulated(text: &str) -> Option<Self> {
        let (value, flag) = text.split_once(',').unwrap_or((text, ""));
        match value.trim() {
            "ausente" => Some(Self::NotFound),
            "repouso" => Some(Self::Asleep(None)),
            number => number.parse().ok().filter(|p| *p <= 100).map(|percent| Self::Active {
                percent,
                charging: flag.trim() == "carregando",
                millivolts: 3500 + u16::from(percent) * 6,
                wired: flag.trim() == "carregando",
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_shows_percentage_voltage_and_link() {
        let active = Status::Active { percent: 72, charging: false, millivolts: 3528, wired: false };
        assert_eq!(active.tooltip(), "Scyrox: 72%\n3,53 V · receptor");
        let charging = Status::Active { percent: 15, charging: true, millivolts: 4000, wired: true };
        assert_eq!(charging.tooltip(), "Scyrox: 15% (carregando)\n4,00 V · cabo");
        assert_eq!(Status::Asleep(Some(72)).tooltip(), "Scyrox: 72% (em repouso)");
        assert_eq!(Status::NotFound.tooltip(), "Scyrox: não encontrado");
    }

    #[test]
    fn tooltip_without_voltage_omits_it() {
        let status = Status::Active { percent: 50, charging: false, millivolts: 0, wired: false };
        assert_eq!(status.tooltip(), "Scyrox: 50%\nreceptor");
    }

    #[test]
    fn tooltip_fits_the_windows_limit() {
        let longest = Status::Active { percent: 100, charging: true, millivolts: 4200, wired: false };
        assert!(longest.tooltip().chars().count() < 127);
    }

    #[test]
    fn parses_simulated_values() {
        assert!(matches!(Status::simulated("15,carregando"), Some(Status::Active { percent: 15, charging: true, .. })));
        assert_eq!(Status::simulated("ausente"), Some(Status::NotFound));
        assert_eq!(Status::simulated("101"), None);
    }
}
