# Roteiro — overlay 2a (Nautilus/Nemo/Caja, família Python)

- **Escopo**: instalar/remover extensão Python por usuário (Nautilus/Nemo/Caja dirs + ícones hicolor) e validar contrato da extensão contra projeção ADR 0005. Caja runtime `[NV]` (loader python-caja ausente).
- **Decisões SWE**: A (Nautilus+Nemo real; Caja preparado) + A (família separada) + A (contrato+instalação real; GUI visual manual [NV]).
- **Consumidor**: usuário no gerenciador Nautilus/Nemo; painel Tauri (botões instalar/remover).

| # | Passo | Esperado | Automatizável |
|---|---|---|---|
| 1 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py' -v` | 16 tests PASS (cache/projeção, FIFO não bloqueia, troca de badge A→B, contrato GI fake, namespace por processo + contratos Nautilus 4.1 / Nemo 3.0) | sim |
| 2 | `cargo test -p rclone-infra --lib overlay` | 27 PASS (install/remove 3 dirs + ícones; retenção cruzada de ícones nas duas ordens; upgrade falho preserva instalação anterior) | sim |
| 3 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | PASS (inclui XDG rules, destino de instalação, payload legível, comandos registrados) | sim |
| 4 | Instalar payload local em HOME real via comando impl e verificar arquivos | arquivos em `~/.local/share/{nautilus,nemo,caja}-python/extensions/rclone_overlay.py` e ícones em hicolor | sim |
| 5 | Remover payload local e verificar limpeza | arquivos removidos; sem tocar alheios | sim |
| 6 | `cargo fmt --all -- --check` + `cargo clippy --all-targets --locked -- -D warnings` (ou gate relevante) | PASS | sim |
| 7 | Visual manual (SWE): reiniciar Nautilus/Nemo (`nautilus -q` / `nemo -q`), abrir pasta dentro do mount com projeção ativa, confirmar emblema | emblema visível | **não** (manual/[NV]) |
| 7b | Remoção/atualização de emblema: expirar projeção ou fechar o app e reabrir a pasta; trocar o estado de um arquivo (ex.: remote→ok) e reabrir | emblema desaparece/troca sem duplicar | **não** (manual/[NV]; `invalidate_extension_info` só provado contra fake no teste) |
| 8 | Caja runtime | [NV] python-caja loader ausente; arquivo instalado apenas como preparo | não |
