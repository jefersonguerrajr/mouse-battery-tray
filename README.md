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

## Publicar uma versão

Uma tag no formato `v1.2.3` dispara o workflow [`release.yml`](.github/workflows/release.yml), que testa, compila, gera o instalador com o [`instalador.iss`](instalador.iss) e publica a release no GitHub.

```powershell
git tag v0.1.0
git push origin v0.1.0
```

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
