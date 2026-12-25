# Encerra o app, tira o início automático e apaga o que o instalador e o app criaram.
$ErrorActionPreference = 'Stop'

$pasta = "$env:LOCALAPPDATA\Programs\ScyroxBattery"
Get-Process scyrox-tray -ErrorAction SilentlyContinue | Where-Object Path -eq "$pasta\scyrox-tray.exe" |
    ForEach-Object { Stop-Process -Id $_.Id; $_.WaitForExit(5000) | Out-Null }

foreach ($chave in 'Run', 'Explorer\StartupApproved\Run') {
    Remove-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\$chave" -Name ScyroxBattery -ErrorAction SilentlyContinue
}
foreach ($item in $pasta, "$env:LOCALAPPDATA\ScyroxBattery") {
    if (Test-Path $item) { Remove-Item $item -Recurse -Force }
}
'Removido.'
