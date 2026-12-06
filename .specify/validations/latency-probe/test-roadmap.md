# Test Roadmap — latency-probe (ciclo 052)

Escopo: SC-001 metade painel — tempo entre mudança de estado no backend (fake fork flip) e sua visualização no painel real, orçamento 5s, 3 repetições. Fora de escopo: overlay (P2), daemon fork real, p95 estatístico sobre VFS real.

Pré-condições: `python3`, `tesseract`, ImageMagick, Xvfb, cargo/npm; binário debug construído se ausente; Vite dev na porta do `devUrl`.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Prima `local` no arquivo de controle e aguardar OCR `LOCALAVAILABLE` | estado inicial visível (settle) | sim |
| 2 | Virar para `remote`, cronometrar até OCR `REMOTEONLY` | <5s por repetição, 3 repetições | sim |
| 3 | Screenshot final do painel | badges remotos pós-flip legíveis no artefato | sim |
| 4 | CI no head do PR (step + artefato `latency-probe-screenshot`) | GREEN no head exato | sim |

Superfície: janela Tauri real sob Xvfb + captura/OCR.
Rollback: remover script e step; nenhum código de produto muda.
