# scyrox-tray

Mostra a bateria do mouse Scyrox na bandeja do Windows 11. O desenho do projeto e o protocolo estão em [`../PLANO-tray-bateria.md`](../PLANO-tray-bateria.md).

## Instalar, atualizar e remover

```powershell
pwsh -ExecutionPolicy Bypass -File .\instalar.ps1
```

```powershell
pwsh -ExecutionPolicy Bypass -File .\desinstalar.ps1
```

Na primeira execução, a cópia instalada liga o início com o Windows. Depois disso vale o que for escolhido no menu do ícone.

## Desenvolvimento

```powershell
cargo test
```

```powershell
cargo run --example ler
```

Para ver o ícone em um estado sem mexer no mouse, defina `SCYROX_SIMULAR` (`72`, `35`, `15,carregando`, `repouso` ou `ausente`) antes de `cargo run`. Feche antes o app instalado, porque só uma instância roda por vez.

```powershell
$env:SCYROX_SIMULAR = '35'; cargo run
```
