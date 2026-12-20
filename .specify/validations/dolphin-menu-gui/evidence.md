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

## 2026-12-20 (2) — outra base Fedora `[EV]`

- Mesmo lab na base **fedora:44**: `FEDORA_IMAGE=fedora:44 SMOKE_OUT=/var/tmp/dolphin-menu-out-f44 bash scripts/ci/dolphin_menu_validate.sh` → `2026-12-20T13:42:24Z PASS dolphin_menu_validate menu-shown-with-broker absent-without screenshots=/var/tmp/dolphin-menu-out-f44/withbroker.png,/var/tmp/dolphin-menu-out-f44/nobroker.png`.
- A matriz do lab de 2026-12-13 registrou Qt 6.11.3/KF6 6.32 nessa base; a imagem é rolling, então a versão exata deste run é `[NV]` (os logs mostram KF6 6.33.0).
- Com o run de 2026-12-20 na fedora:45 já registrado acima, o menu de ações fica coberto nas **duas bases suportadas**; **outros temas e list view seguem `[NV]`**.

## 2026-12-20 (3) — tema alternativo e list view

- **Tema alternativo `[EV]`**: variante do lab com `QT_STYLE_OVERRIDE=Fusion` → `2026-12-20T15:00:35Z PASS dolphin_menu_validate menu-shown-with-broker absent-without` (SMOKE_OUT=/var/tmp/dolphin-menu-fusion).
- **List view `[NV]`**: variante com `ViewMode=1` (Details) e clique na linha → `FAIL inner falhou rc=1` (SMOKE_OUT=/var/tmp/dolphin-menu-listview). O log mostra `STAGE_OK withbroker`, `REQ MENU_ITEMS /tmp/w/demo` (o menu apareceu) e `INNER FAIL broker não recebeu REFRESH do click-through`: o driver usa coordenadas fixas do modo ícones no passo de click-through. Adaptar o driver (OCR do item, como no estágio de cópia) é o próximo passo; list view segue `[NV]`.
