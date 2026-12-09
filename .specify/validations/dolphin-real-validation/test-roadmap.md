# Roteiro de testes — validação real do overlay Dolphin (ciclo 079)

- **Slug**: `dolphin-real-validation`
- **Escopo**: `shell_integration/dolphin/{rcloneoverlayplugin.cpp,probe/plugin_probe.cpp,README.md}`
  e o novo `scripts/ci/dolphin_overlay_validate.sh`.
- **IDs**: FR-005–FR-007; SC-002/SC-003 (parcial: só Dolphin); gates 1–3 do assess
  `overlay-integrations`.
- **Pré-condições**: Fedora com `qt6-qtbase-devel` e `kf6-kio-devel` (instalados pelo SWE em
  2026-12-09); para `--gui`: Xvfb, ImageMagick, dbus-run-session e Dolphin.
- **Superfícies**: plugin C++ (oráculo `QPluginLoader`), script CLI e UI real do Dolphin sob Xvfb.
- **Capturas**: saída de terminal; no `--gui`, screenshots comparados por pixel.
- **Rollback**: `git revert` do merge; nada é instalado no sistema.

| # | Ação | Resultado esperado | Automatizável? |
|---|------|--------------------|----------------|
| 1 | `scripts/ci/dolphin_overlay_validate.sh` sem toolchain | `SKIP` + exit 77, nunca falso RED | sim (simulável por PATH) |
| 2 | Build direto (moc + g++) com headers reais | plugin `.so` e probe compilados | sim (local) |
| 3 | Projeção fresca | 6/6: ok, syncing, error, sem badge, subdir remote, fora do root vazio | sim (local) |
| 4 | Projeção expirada | 6/6 vazios (nada pintado) | sim (local) |
| 5 | Benchmark 100k chamadas ×3 | mediana < 100 µs (O(1)) | sim (local) |
| 6 | `--gui`: Dolphin sob Xvfb, projeção fresca → reescrita idêntica → expirada | controle = 0 px; expiração > 50 px concentrados em componentes ~20×20 | sim (local) |
| 7 | Gate completo do PR | `verify_heavy` verde | sim (remoto) |
