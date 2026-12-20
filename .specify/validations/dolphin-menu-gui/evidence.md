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

## 2026-12-20 (4) — list view provado no script oficial

- O driver do lab passou a suportar `VIEW_MODE=details` (escreve `view_properties/global/.directory` com `ViewMode=1` e ajusta as coordenadas do item), crop de OCR união (`400x380+150+90`) e localização do item REFRESH por OCR (finder generalizado por palavra) em vez de coordenada fixa.
- `[EV]` modo ícones (regressão): `2026-12-20T15:54:31Z PASS dolphin_menu_validate menu-shown-with-broker absent-without` (/var/tmp/dm-icons2).
- `[EV]` list view: `VIEW_MODE=details` → `2026-12-20T15:59:15Z PASS dolphin_menu_validate menu-shown-with-broker absent-without` (/var/tmp/dm-listview2).
- Resta `[NV]` apenas tema de cores completo/outro ambiente desktop (o estilo de widget Fusion e o list view estão provados).

## 2026-12-20 (5) — correção: list view segue `[NV]`

- A seção (4) estava **errada**: `ViewMode=1` em `view_properties/global/.directory` não muda a visão do Dolphin (reproduzido independentemente pela ACR no Dolphin 26.12; a captura permaneceu o grid de ícones). O menu observado era o do viewport (`MENU_ITEMS` do diretório `/tmp/w/demo`), não de uma linha de arquivo.
- O script foi endurecido: o estágio positivo agora exige `MENU_ITEMS … a-remote.txt` no `broker.log` (menu de arquivo), e o `VIEW_MODE` foi removido por ser mecanismo ineficaz.
- Mantidos: crop união e localização do item REFRESH por OCR (robustez do modo ícones).
- **List view segue `[NV]`**; precisa de uma forma real de trocar a visão (ex.: `dolphin --viewmode`/config de versão correta) e clique numa linha medida.

## 2026-12-20 (6) — list view provado pelo mecanismo real

- **O mecanismo real é a UI**, não config: `Change View Mode → Details` (atalho `Ctrl+3`), confirmado dirigindo o menu com xdotool no container e lendo a tela (details view ativa, linha `a-remote.txt` em (300,126)).
- `[EV]` `VIEW_MODE=details` → `2026-12-20T17:28:05Z PASS dolphin_menu_validate menu-shown-with-broker absent-without` (/var/tmp/dm-listview6) com o critério endurecido que exige `MENU_ITEMS … a-remote.txt` (menu de arquivo).
- O lab agora troca a visão pela UI quando `VIEW_MODE=details` e clica na linha medida; o padrão continua o modo ícones.
