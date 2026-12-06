# Test Roadmap — dolphin-overlay-spike (ciclo 055)

- **Slug**: dolphin-overlay-spike
- **Tipo**: IMPLEMENTAÇÃO (spike de shell Linux; ADR 0005 como substrato)
- **Âncora**: branch `feature/055-dolphin-overlay-spike` @ `origin/dev` (`cd91ca0`)
- **IDs**: FR-005, FR-007, FR-014 (parcial); SC-001/SC-003 metade shell (parcial)
- **Superfície**: UI real (Dolphin, `DISPLAY=:0`) + CLI (probe oráculo). Capturas obrigatórias: tela do Dolphin com/sem plugin e contagens de pixels.

## Passos

1. **Headers dev sem root** — `dnf download --resolve kf6-kio-devel qt6-qtbase-devel extra-cmake-modules` + extração `rpm2cpio|cpio` em prefixo `/tmp`; binário compila com `moc`+`g++`.
2. **Instalação por usuário** — `.so` em `~/.local/share/qt6/plugins/kf6/overlayicon/` + ícones hicolor; Dolphin carrega com `QT_PLUGIN_PATH` (sem ele não carrega; gate de packaging da distro).
3. **Mapeamento por path e escopo** — probe oráculo: 5 paths do cenário + 1 fora → badges esperados e vazio para não gerenciado/fora.
4. **TTL/frescor** — projeção vencida ⇒ todos NOP; restaurada ⇒ PASS.
5. **Custo por pintura** — `--bench` 100k chamadas com 5 e com 10.004 entradas: µs/chamada constante.
6. **Coexistência** — plugin de sistema `mountedisooverlay.so` permanece presente enquanto o de usuário renderiza.
7. **Latência projeção→shell** — troca atômica de badge com Dolphin aberto; capturas sucessivas.
8. **Desligar/limpar** — sem `QT_PLUGIN_PATH` os badges somem; `.so`/ícones removidos ao final.
9. **CI remota** — `verify.sh` verde no head exato + ACR independente antes do merge.

## Rollback

Reverter o PR (nenhum código Rust/produto é tocado) e remover a instalação per-user documentada no README; a projeção expira por TTL.

## Automatizável?

Passos 1–6 e 8–9 são determinísticos por CLI/probe/pixels. Passo 7 depende de captura de tela real com cadência de ~1,4 s (parcialmente automatizável). Instalação em uma 2ª distro é `[NV]` neste host.
