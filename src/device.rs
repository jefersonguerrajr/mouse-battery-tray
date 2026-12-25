//! Encontra o mouse (ou o receptor) e faz as consultas via HID.

use std::time::{Duration, Instant};

use hidapi::{HidApi, HidDevice, HidError, HidResult};

use crate::protocol::{self, Battery, CMD_BATTERY, CMD_ONLINE, FRAME_LEN, Frame};

const VENDOR_ID: u16 = 0x3554;
const WIRED_IDS: [u16; 2] = [0xF5F6, 0xF515];
const WIRELESS_IDS: [u16; 3] = [0xF5F4, 0xF5F7, 0xF517];
const USAGE_PAGE: u16 = 0xFF02;
const USAGE: u16 = 0x02;
const REPLY_TIMEOUT: Duration = Duration::from_millis(800);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// Nem mouse com cabo nem receptor.
    NotFound,
    /// Receptor presente, mas o mouse está em repouso ou desligado.
    Asleep,
    Battery { battery: Battery, wired: bool },
}

/// Lê a bateria. A interface é reaberta a cada chamada, para acompanhar a
/// troca entre cabo e receptor e a remoção do dispositivo.
pub fn read(api: &mut HidApi) -> Reading {
    try_read(api).unwrap_or(Reading::NotFound)
}

fn try_read(api: &mut HidApi) -> HidResult<Reading> {
    api.reset_devices()?;
    api.add_devices(VENDOR_ID, 0)?;

    // Com o cabo conectado o receptor costuma continuar presente: o cabo vem primeiro.
    let mut result = Reading::NotFound;
    for ids in [&WIRED_IDS[..], &WIRELESS_IDS[..]] {
        let interfaces = api.device_list().filter(|d| {
            d.vendor_id() == VENDOR_ID
                && ids.contains(&d.product_id())
                && d.usage_page() == USAGE_PAGE
                && d.usage() == USAGE
        });
        for info in interfaces {
            match info.open_device(api).and_then(|device| query_battery(&device)) {
                Ok(Some(battery)) => {
                    return Ok(Reading::Battery { battery, wired: ids == &WIRED_IDS[..] });
                }
                Ok(None) => result = Reading::Asleep,
                Err(_) => {}
            }
        }
    }
    Ok(result)
}

/// `Ok(None)` quando o mouse não está ativo.
fn query_battery(device: &HidDevice) -> HidResult<Option<Battery>> {
    let online = query(device, CMD_ONLINE, protocol::parse_online)?
        .ok_or(HidError::HidApiError { message: "sem resposta do dispositivo".into() })?;
    if !online {
        return Ok(None);
    }
    query(device, CMD_BATTERY, protocol::parse_battery)
}

/// Envia a consulta e espera a resposta dela, ignorando relatórios de outros
/// comandos (o S-center aberto ao mesmo tempo, por exemplo).
fn query<T>(device: &HidDevice, command: u8, parse: fn(&[u8]) -> Option<T>) -> HidResult<Option<T>> {
    device.write(&protocol::request(command))?;
    let deadline = Instant::now() + REPLY_TIMEOUT;
    let mut buffer: Frame = [0; FRAME_LEN];
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        let size = device.read_timeout(&mut buffer, left.as_millis() as i32)?;
        if let Some(value) = parse(&buffer[..size]) {
            return Ok(Some(value));
        }
    }
}
