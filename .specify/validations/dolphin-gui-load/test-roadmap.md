# Roteiro de Testes — dolphin-gui-load

- **Escopo**: provar a carga real dos plugins Dolphin (overlay) numa **janela Dolphin real**, não só no probe `QPluginLoader`, em Linux desktop (KDE/Qt6/KF6).
- **Item de backlog**: `[NV]` "carga do `.so` do Dolphin em janela Dolphin real em máquinas variadas" (ROADMAP §4/M2; OBJETIVO §9/P2; AGENTS.md).
- **Pré-condições**: `dolphin`, `xvfb-run`, `dbus-run-session`, ImageMagick (`import`/`compare`), `qtpaths6` + `moc`, headers Qt6 e KF6 KIO, `g++`.
- **Superfície**: UI real (Dolphin) em display virtual. **Automatizável**: sim.

## Passos

| # | Ação | Resultado esperado | Automatizável |
|---|---|---|---|
| 1 | Build do plugin de overlay e do probe com `moc` + `g++` | `PASS build` | sim |
| 2 | Projeção fresca: 5 entradas sob o demo (4 com badge esperado + 1 controle sem badge) + 1 fora da raiz | 6/6 mapeamentos corretos; fora da raiz não pinta | sim |
| 3 | Projeção expirada (entradas presentes, TTL no passado) | 6/6 sem emblema | sim |
| 4 | Benchmark de 100k chamadas com 4 e com 10k entradas | mediana < 100 µs/call nas duas | sim |
| 5 | Dolphin real sob Xvfb com `QT_PLUGIN_PATH` para o plugin instalado num HOME falso; captura da janela | emblemas pintados | sim |
| 6 | Reescrita idêntica da projeção (novo mtime, mesmo conteúdo) | diff de pixels = 0 | sim |
| 7 | Expiração da projeção | diff de pixels > 50 (emblemas limpam) | sim |

## Rollback

Nada persiste: o script usa HOME, `XDG_RUNTIME_DIR` e diretórios temporários próprios sob Xvfb e remove tudo ao sair; o plugin não é instalado no HOME real. A sessão Dolphin do operador (`DISPLAY=:0`) não é tocada.

## Evidência

`evidence.md` neste diretório, gerada por `scripts/ci/dolphin_overlay_validate.sh --gui`.
