# Evidence — menu de ações lite no Dolphin real

- **Data**: 2026-12-20
- **Venue**: container Fedora (script `scripts/ci/dolphin_menu_validate.sh`), Dolphin real em display virtual (Xvfb), sem janela na tela do operador.
- **Comando**: `SMOKE_OUT=/var/tmp/dolphin-menu-out bash scripts/ci/dolphin_menu_validate.sh`

## Resultado `[EV]`

`PASS dolphin_menu_validate menu-shown-with-broker absent-without screenshots=/var/tmp/dolphin-menu-out/withbroker.png,/var/tmp/dolphin-menu-out/nobroker.png`

- Positivo: com o broker fake no ar, o menu de contexto do Dolphin mostra os itens lite ("Atualizar listagem", "Baixar cópia para…"), confirmados por OCR; os cliques alcançam o broker (`REFRESH` e `DOWNLOAD_COPY`, click-throughs da spec 006).
- Negativo: com o broker fora, nenhum item lite aparece.
- Capturas versionadas em `docs/media/dolphin-menu-gui/assets/{withbroker,nobroker}.png` (1280×800).

## Limites

- Prova o plugin de ações e o click-through no Dolphin real sob display virtual; **não** cobre outros temas, list view, nem outros Qt/KDE (seguem `[NV]`).
