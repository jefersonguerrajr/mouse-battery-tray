// Sem janela de console no build de release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, fs, ptr, thread};

use hidapi::HidApi;
use scyrox_tray::device::{self, Reading};
use scyrox_tray::level::Smoother;
use scyrox_tray::status::Status;
use scyrox_tray::{autostart, icon};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, PostQuitMessage, SetTimer, TranslateMessage, WM_TIMER,
};

/// Nome no registro e das pastas em `%LOCALAPPDATA%`.
const APP: &str = "ScyroxBattery";
const POLL_ACTIVE: Duration = Duration::from_secs(60 * 60);
const POLL_IDLE: Duration = Duration::from_secs(10);
const TICK_MS: u32 = 1000;

fn main() {
    if already_running() {
        return;
    }
    enable_autostart_on_first_run();

    let autostart_item =
        CheckMenuItem::new("Iniciar com o Windows", true, autostart::is_enabled(APP), None);
    let check_item = MenuItem::new("Verificar", true, None);
    let quit_item = MenuItem::new("Sair", true, None);
    let menu = Menu::new();
    menu.append_items(&[
        &check_item,
        &autostart_item,
        &PredefinedMenuItem::separator(),
        &quit_item,
    ])
    .expect("não foi possível montar o menu");
    let tray = build_tray(&menu);

    let (sender, receiver) = mpsc::channel();
    // Pedidos de verificação manual, do menu para a thread de leitura.
    let (check_sender, check_receiver) = mpsc::channel();
    match env::var("SCYROX_SIMULAR").ok().and_then(|v| Status::simulated(&v)) {
        Some(status) => sender.send(status).expect("canal fechado"),
        None => {
            thread::spawn(move || poll(sender, check_receiver));
        }
    }

    let mut shown = None;
    let mut message = MSG::default();
    unsafe {
        // O timer garante que o loop acorde para ler o canal, mesmo sem interação.
        SetTimer(ptr::null_mut(), 0, TICK_MS, None);
        while GetMessageW(&mut message, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);

            while let Ok(event) = MenuEvent::receiver().try_recv() {
                if event.id == *quit_item.id() {
                    PostQuitMessage(0);
                } else if event.id == *check_item.id() {
                    // Na simulação não há thread de leitura, e o pedido é ignorado.
                    let _ = check_sender.send(());
                } else if event.id == *autostart_item.id() {
                    // O item já alternou a marca ao ser clicado.
                    set_autostart(autostart_item.is_checked());
                }
            }
            if let Some(status) = receiver.try_iter().last()
                && shown != Some(status)
            {
                show(&tray, status);
                shown = Some(status);
            }
            if message.message == WM_TIMER {
                autostart_item.set_checked(autostart::is_enabled(APP));
            }
        }
    }
}

/// O mutex fica aberto até o processo terminar.
fn already_running() -> bool {
    let name: Vec<u16> = "Local\\ScyroxBatteryTray\0".encode_utf16().collect();
    unsafe {
        CreateMutexW(ptr::null(), 0, name.as_ptr());
        GetLastError() == ERROR_ALREADY_EXISTS
    }
}

fn tray_image(status: Option<Status>) -> Icon {
    let pixels = icon::render(
        status.and_then(Status::percent),
        status.is_some_and(Status::charging),
    );
    Icon::from_rgba(pixels, icon::SIZE as u32, icon::SIZE as u32).expect("ícone inválido")
}

fn build_tray(menu: &Menu) -> TrayIcon {
    // Logo após o login a barra de tarefas pode ainda não aceitar ícones.
    let mut attempts = 0;
    loop {
        let result = TrayIconBuilder::new()
            .with_menu(Box::new(menu.clone()))
            .with_menu_on_left_click(false)
            .with_tooltip("Scyrox: procurando o mouse")
            .with_icon(tray_image(None))
            .build();
        match result {
            Ok(tray) => return tray,
            Err(error) if attempts == 30 => panic!("não foi possível criar o ícone: {error}"),
            Err(_) => {
                attempts += 1;
                thread::sleep(Duration::from_secs(2));
            }
        }
    }
}

fn show(tray: &TrayIcon, status: Status) {
    #[cfg(debug_assertions)]
    eprintln!("{status:?} -> {}", status.tooltip());
    // Uma falha aqui é passageira (Explorer reiniciando); a próxima leitura tenta de novo.
    let _ = tray.set_icon(Some(tray_image(Some(status))));
    let _ = tray.set_tooltip(Some(status.tooltip()));
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// `%LOCALAPPDATA%\<parts>`
fn local_dir(parts: &[&str]) -> Option<PathBuf> {
    let mut path = PathBuf::from(env::var_os("LOCALAPPDATA")?);
    path.extend(parts);
    Some(path)
}

fn load(path: &Path) -> Option<Smoother> {
    let text = fs::read_to_string(path).ok()?;
    let (percent, updated) = text.trim().split_once(' ')?;
    Some(Smoother::restore(percent.parse().ok()?, updated.parse().ok()?))
}

fn save(path: &Path, smoother: &Smoother) {
    if let (Some((percent, updated)), Some(dir)) = (smoother.state(), path.parent()) {
        // Sem o arquivo, o app apenas perde o último valor ao reiniciar.
        let _ = fs::create_dir_all(dir).and_then(|()| fs::write(path, format!("{percent} {updated}")));
    }
}

/// Lê o mouse em uma thread própria, para que o HID nunca trave o menu.
fn poll(sender: Sender<Status>, check: Receiver<()>) {
    let state_file = local_dir(&[APP, "state.txt"]);
    let mut smoother = state_file.as_deref().and_then(load).unwrap_or_default();
    let mut api = loop {
        match HidApi::new() {
            Ok(api) => break api,
            Err(_) => thread::sleep(POLL_IDLE),
        }
    };
    loop {
        let (status, wait) = match device::read(&mut api) {
            Reading::Battery { battery, wired } => {
                let percent = smoother.update(battery, now());
                if let Some(path) = &state_file {
                    save(path, &smoother);
                }
                let status = Status::Active {
                    percent,
                    charging: battery.charging,
                    millivolts: battery.millivolts,
                    wired,
                };
                (status, POLL_ACTIVE)
            }
            Reading::Asleep => (Status::Asleep(smoother.state().map(|s| s.0)), POLL_IDLE),
            Reading::NotFound => (Status::NotFound, POLL_IDLE),
        };
        if sender.send(status).is_err() {
            return;
        }
        // Espera o próximo horário ou um pedido do menu. Após a leitura, a
        // contagem recomeça conforme o resultado (1 hora ou 10 segundos).
        match check.recv_timeout(wait) {
            // Cliques repetidos valem por uma única leitura.
            Ok(()) => while check.try_recv().is_ok() {},
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn set_autostart(enabled: bool) {
    let result = if enabled {
        env::current_exe().and_then(|exe| autostart::enable(APP, &exe))
    } else {
        autostart::disable(APP)
    };
    // Em caso de erro, o próximo tick devolve a marca ao estado real.
    if let Err(error) = result {
        eprintln!("início automático: {error}");
    }
}

/// Liga o início automático uma única vez, e só para a cópia instalada, para o
/// registro nunca apontar para a pasta de compilação.
fn enable_autostart_on_first_run() {
    let (Some(install), Some(marker), Ok(exe)) = (
        local_dir(&["Programs", APP]),
        local_dir(&[APP, "autostart-configurado"]),
        env::current_exe(),
    ) else {
        return;
    };
    if exe.parent() != Some(install.as_path()) || marker.exists() {
        return;
    }
    set_autostart(true);
    if let Some(dir) = marker.parent() {
        let _ = fs::create_dir_all(dir).and_then(|()| fs::write(&marker, ""));
    }
}
