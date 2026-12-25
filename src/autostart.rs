//! Início com o Windows, pela chave `Run` do usuário atual (não exige administrador).

use std::io::{self, ErrorKind};
use std::path::Path;

use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Onde o Gerenciador de Tarefas registra que um item foi desativado.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

fn user() -> RegKey {
    RegKey::predef(HKEY_CURRENT_USER)
}

fn delete(path: &str, name: &str) -> io::Result<()> {
    match user().open_subkey_with_flags(path, KEY_SET_VALUE).and_then(|key| key.delete_value(name)) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

pub fn is_enabled(name: &str) -> bool {
    let registered = user()
        .open_subkey_with_flags(RUN, KEY_READ)
        .and_then(|key| key.get_value::<String, _>(name))
        .is_ok();
    // Primeiro byte ímpar significa desativado.
    let disabled = user()
        .open_subkey_with_flags(APPROVED, KEY_READ)
        .and_then(|key| key.get_raw_value(name))
        .is_ok_and(|value| value.bytes.first().is_some_and(|b| b & 1 == 1));
    registered && !disabled
}

pub fn enable(name: &str, exe: &Path) -> io::Result<()> {
    let (run, _) = user().create_subkey(RUN)?;
    run.set_value(name, &format!("\"{}\"", exe.display()))?;
    delete(APPROVED, name)
}

pub fn disable(name: &str) -> io::Result<()> {
    delete(RUN, name)?;
    delete(APPROVED, name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enables_and_disables() {
        let name = "ScyroxBatteryTest";
        disable(name).unwrap();
        assert!(!is_enabled(name));
        enable(name, Path::new(r"C:\teste\app.exe")).unwrap();
        assert!(is_enabled(name));
        disable(name).unwrap();
        assert!(!is_enabled(name));
    }
}
