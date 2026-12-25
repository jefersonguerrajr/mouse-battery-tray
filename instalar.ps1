# Compila e instala em %LOCALAPPDATA%\Programs\ScyroxBattery, sem precisar de administrador.
$ErrorActionPreference = 'Stop'

$cargo = (Get-Command cargo -ErrorAction SilentlyContinue).Source ?? "$env:USERPROFILE\.cargo\bin\cargo.exe"
& $cargo build --release --manifest-path "$PSScriptRoot\Cargo.toml"
if ($LASTEXITCODE) { throw 'A compilação falhou.' }

$pasta = "$env:LOCALAPPDATA\Programs\ScyroxBattery"
$exe = "$pasta\scyrox-tray.exe"

# Uma versão já em execução impede a cópia.
Get-Process scyrox-tray -ErrorAction SilentlyContinue | Where-Object Path -eq $exe |
    ForEach-Object { Stop-Process -Id $_.Id; $_.WaitForExit(5000) | Out-Null }

New-Item -ItemType Directory -Force $pasta | Out-Null
Copy-Item "$PSScriptRoot\target\release\scyrox-tray.exe" $exe -Force
Start-Process $exe
"Instalado em $exe"
