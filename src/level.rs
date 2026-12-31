//! Porcentagem exibida: mesma conta do S-center (tensão → %, depois suavização).

use crate::protocol::Battery;

/// Tensão, em mV, a cada 5% de carga.
const TABLE: [u16; 21] = [
    3050, 3420, 3480, 3540, 3600, 3660, 3720, 3760, 3800, 3840, 3880, 3920, 3940, 3960, 3980, 4000,
    4020, 4040, 4060, 4080, 4110,
];
/// Descarregando ou carregando, o valor exibido anda no máximo 1% neste intervalo.
const SECONDS_PER_STEP: u64 = 10;
/// Passado este tempo sem leitura, o valor anterior é descartado.
const STALE_AFTER: u64 = 2 * 60 * 60;
/// Ao informar este nível pela primeira vez, a exibição é fixada nele.
const LOW_LEVEL: u8 = 15;
/// A tensão medida durante a carga é mais alta que a real.
const CHARGING_OFFSET: u8 = 10;
/// Leituras seguidas de 100% para considerar a carga completa.
const FULL_READINGS: u8 = 8;

pub fn from_millivolts(millivolts: u16, charging: bool) -> u8 {
    let max = TABLE[TABLE.len() - 1];
    if millivolts >= max {
        return if charging && millivolts > max { 99 } else { 100 };
    }
    let upper = TABLE.iter().position(|&v| millivolts < v).unwrap_or(0);
    let mut percent = if upper == 0 {
        0.0
    } else {
        let (low, high) = (f64::from(TABLE[upper - 1]), f64::from(TABLE[upper]));
        (f64::from(millivolts) - low) / ((high - low) / 5.0) + (upper as f64 - 1.0) * 5.0
    };
    // O S-center soma 1 nestes dois valores exatos.
    if percent == 0.0 || percent == 15.0 {
        percent += 1.0;
    }
    percent.round() as u8
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Smoother {
    /// Valor exibido e o instante (s desde 1970) em que foi atualizado.
    state: Option<(u8, u64)>,
    low_applied: bool,
    full_readings: u8,
}

impl Smoother {
    pub fn restore(percent: u8, updated: u64) -> Self {
        Self { state: Some((percent.min(100), updated)), ..Self::default() }
    }

    pub fn state(&self) -> Option<(u8, u64)> {
        self.state
    }

    pub fn update(&mut self, battery: Battery, now: u64) -> u8 {
        let target = if battery.millivolts > 0 {
            from_millivolts(battery.millivolts, battery.charging)
        } else {
            battery.level
        };

        let (mut shown, mut updated) = match self.state {
            Some((shown, updated)) if now.saturating_sub(updated) <= STALE_AFTER => (shown, updated),
            _ => (target, now),
        };
        let steps = (now.saturating_sub(updated) / SECONDS_PER_STEP).min(100) as u8;
        if steps > 0 {
            updated = now;
        }

        if battery.charging {
            self.low_applied = false;
            let ceiling = target.saturating_sub(CHARGING_OFFSET);
            if shown < ceiling {
                shown = shown.saturating_add(steps).min(ceiling);
            } else if shown >= 85 && target >= 95 {
                // Fim de carga: 1% por minuto até 99%.
                shown = shown.saturating_add(steps / 6).min(99).max(shown);
            }
            self.full_readings = if battery.level == 100 {
                (self.full_readings + 1).min(FULL_READINGS)
            } else {
                0
            };
            if self.full_readings == FULL_READINGS {
                shown = 100;
            }
        } else {
            self.full_readings = 0;
            if target < shown {
                shown = shown.saturating_sub(steps).max(target);
            }
            if battery.level > LOW_LEVEL {
                self.low_applied = false;
            } else if !self.low_applied && shown >= LOW_LEVEL {
                self.low_applied = true;
                shown = LOW_LEVEL;
            }
        }

        self.state = Some((shown, updated));
        shown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_battery(millivolts: u16) -> Battery {
        Battery { level: 50, charging: false, millivolts }
    }

    fn charging(millivolts: u16) -> Battery {
        Battery { level: 50, charging: true, millivolts }
    }

    #[test]
    fn converts_voltage_with_the_site_table() {
        assert_eq!(from_millivolts(2900, false), 1);
        assert_eq!(from_millivolts(3050, false), 1);
        assert_eq!(from_millivolts(3420, false), 5);
        assert_eq!(from_millivolts(3528, false), 14);
        assert_eq!(from_millivolts(3540, false), 16);
        assert_eq!(from_millivolts(3840, false), 45);
        assert_eq!(from_millivolts(4095, false), 98);
        assert_eq!(from_millivolts(4110, false), 100);
        assert_eq!(from_millivolts(4150, false), 100);
        assert_eq!(from_millivolts(4150, true), 99);
    }

    #[test]
    fn falls_back_to_the_reported_level_without_voltage() {
        let mut smoother = Smoother::default();
        assert_eq!(smoother.update(Battery { level: 73, charging: false, millivolts: 0 }, 0), 73);
    }

    #[test]
    fn discharging_only_goes_down_one_percent_per_ten_seconds() {
        let mut smoother = Smoother::default();
        assert_eq!(smoother.update(on_battery(3840), 0), 45);
        assert_eq!(smoother.update(on_battery(3600), 30), 42);
        assert_eq!(smoother.update(on_battery(3960), 90), 42);
    }

    #[test]
    fn polls_faster_than_one_step_still_move() {
        let mut smoother = Smoother::default();
        smoother.update(on_battery(3840), 0);
        assert_eq!(smoother.update(on_battery(3600), 5), 45);
        assert_eq!(smoother.update(on_battery(3600), 10), 44);
    }

    #[test]
    fn discards_a_stale_value() {
        let mut smoother = Smoother::restore(20, 0);
        assert_eq!(smoother.update(on_battery(3960), STALE_AFTER + 1), 65);
    }

    #[test]
    fn keeps_a_recent_value_after_restart() {
        let mut smoother = Smoother::restore(45, 1000);
        assert_eq!(smoother.update(on_battery(3600), 1005), 45);
    }

    #[test]
    fn snaps_to_fifteen_once_when_the_mouse_reports_low() {
        let low = Battery { level: 15, charging: false, millivolts: 3600 };
        let mut smoother = Smoother::default();
        assert_eq!(smoother.update(low, 0), 15);
        assert_eq!(smoother.update(Battery { millivolts: 3480, ..low }, 60), 10);
    }

    #[test]
    fn charging_rises_but_discounts_the_inflated_voltage() {
        let mut smoother = Smoother::default();
        smoother.update(on_battery(3600), 0); // 20%
        assert_eq!(smoother.update(charging(3840), 60), 26); // alvo 45, teto 35
        assert_eq!(smoother.update(charging(3840), 600), 35);
    }

    #[test]
    fn reaches_full_after_eight_readings_of_one_hundred() {
        let full = Battery { level: 100, charging: true, millivolts: 4200 };
        let mut smoother = Smoother::restore(90, 0);
        for i in 1..8 {
            assert!(smoother.update(full, i * 60) < 100);
        }
        assert_eq!(smoother.update(full, 8 * 60), 100);
    }
}
