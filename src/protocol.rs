//! Pacotes HID do receptor Scyrox: montagem e validação, sem acesso a hardware.

pub const REPORT_ID: u8 = 0x08;
pub const FRAME_LEN: usize = 17;
pub const CMD_ONLINE: u8 = 0x03;
pub const CMD_BATTERY: u8 = 0x04;

/// A soma dos 17 bytes de um pacote válido, módulo 256.
const CHECKSUM_TOTAL: u8 = 0x55;

pub type Frame = [u8; FRAME_LEN];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Battery {
    /// Nível informado pelo mouse, em %.
    pub level: u8,
    pub charging: bool,
    pub millivolts: u16,
}

fn sum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0, |acc, b| acc.wrapping_add(*b))
}

/// Monta uma consulta sem dados.
pub fn request(command: u8) -> Frame {
    let mut frame = [0; FRAME_LEN];
    frame[0] = REPORT_ID;
    frame[1] = command;
    frame[16] = CHECKSUM_TOTAL.wrapping_sub(sum(&frame[..16]));
    frame
}

/// Devolve os bytes de dados se `frame` for uma resposta válida para `command`.
fn payload(frame: &[u8], command: u8, min_len: u8) -> Option<&[u8]> {
    let valid = frame.len() == FRAME_LEN
        && frame[0] == REPORT_ID
        && frame[1] == command
        && frame[2] == 0
        && (min_len..=10).contains(&frame[5])
        && sum(frame) == CHECKSUM_TOTAL;
    valid.then(|| &frame[6..16])
}

/// `true` se o mouse está ativo; `false` se está em repouso ou desligado.
pub fn parse_online(frame: &[u8]) -> Option<bool> {
    payload(frame, CMD_ONLINE, 1).map(|data| data[0] == 1)
}

pub fn parse_battery(frame: &[u8]) -> Option<Battery> {
    payload(frame, CMD_BATTERY, 2).map(|data| Battery {
        level: data[0].min(100),
        charging: data[1] == 1,
        millivolts: u16::from_be_bytes([data[2], data[3]]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Quadros capturados de um receptor real (PID 0xF5F7).
    const OFFLINE: Frame = [8, 3, 0, 0, 0, 1, 0, 0xB6, 0x12, 0xB6, 0, 0, 0, 0, 0, 0, 0xCB];
    const ONLINE: Frame = [8, 3, 0, 0, 0, 1, 1, 0xB6, 0x12, 0xB6, 0, 0, 0, 0, 0, 0, 0xCA];
    const BATTERY: Frame = [8, 4, 0, 0, 0, 2, 0x0F, 0, 0x0D, 0xC8, 0, 0, 0, 0, 0, 0, 0x63];

    #[test]
    fn builds_the_requests_sent_by_the_site() {
        assert_eq!(request(CMD_ONLINE), [8, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x4A]);
        assert_eq!(request(CMD_BATTERY), [8, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x49]);
    }

    #[test]
    fn parses_captured_responses() {
        assert_eq!(parse_online(&OFFLINE), Some(false));
        assert_eq!(parse_online(&ONLINE), Some(true));
        assert_eq!(parse_battery(&BATTERY), Some(Battery { level: 15, charging: false, millivolts: 3528 }));
    }

    #[test]
    fn rejects_corrupted_or_unrelated_frames() {
        let mut bad_checksum = BATTERY;
        bad_checksum[6] = 99;
        assert_eq!(parse_battery(&bad_checksum), None);
        assert_eq!(parse_battery(&ONLINE), None);
        assert_eq!(parse_battery(&BATTERY[..16]), None);
        // Resposta sem dados: é a própria pergunta ecoada.
        assert_eq!(parse_battery(&request(CMD_BATTERY)), None);
    }
}
