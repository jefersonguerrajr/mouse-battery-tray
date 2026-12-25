//! Embute no `.exe` o ícone e o manifesto (DPI e controles visuais atuais).

use std::{env, fs, path::PathBuf};

#[allow(dead_code)]
#[path = "src/icon.rs"]
mod icon;

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
        processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#;

/// Um `.ico` com uma única imagem de 32 bits.
fn ico(rgba: &[u8]) -> Vec<u8> {
    let size = icon::SIZE as u32;
    let mask = vec![0u8; icon::SIZE * 4];
    let bytes = 40 + rgba.len() + mask.len();

    let mut out = vec![0, 0, 1, 0, 1, 0, size as u8, size as u8, 0, 0, 1, 0, 32, 0];
    out.extend((bytes as u32).to_le_bytes());
    out.extend(22u32.to_le_bytes());
    // Cabeçalho do bitmap: a altura conta a imagem e a máscara.
    out.extend([40u32, size, size * 2].iter().flat_map(|v| v.to_le_bytes()));
    out.extend([1u16, 32].iter().flat_map(|v| v.to_le_bytes()));
    out.extend([0u8; 24]);
    // Linhas de baixo para cima, em BGRA.
    for row in rgba.chunks(icon::SIZE * 4).rev() {
        out.extend(row.chunks(4).flat_map(|p| [p[2], p[1], p[0], p[3]]));
    }
    out.extend(mask);
    out
}

fn main() {
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    fs::write(out.join("app.ico"), ico(&icon::render(Some(75), false))).expect("app.ico");
    fs::write(out.join("app.manifest"), MANIFEST).expect("app.manifest");
    fs::write(out.join("app.rc"), "1 ICON \"app.ico\"\n1 24 \"app.manifest\"\n").expect("app.rc");
    embed_resource::compile(out.join("app.rc"), embed_resource::NONE)
        .manifest_required()
        .expect("falha ao compilar os recursos");
}
