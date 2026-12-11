# Evidência — ciclo 105 (broker no app + menu Nautilus)

- **Head**: ver PR (gate pinado no head exato).
- **Lab**: `scripts/ci/nautilus_menu_validate.sh` PASS em container Ubuntu 24.04 (Nautilus real + extensão real + broker fake com log):
  - positivo: menu de contexto mostra "Atualizar listagem" (ativa) e "Copiar link público" (desabilitada, conforme o fake) — `menu-withbroker.png` (inspeção visual direta, 2026-12-11);
  - negativo: sem broker, o mesmo gesto não mostra os itens — `menu-nobroker.png`;
  - a requisição `MENU_ITEMS` do arquivo de demo foi registrada pelo broker fake durante o run (asserção interna do lab; log não versionado).
- **Testes**: Python 29 OK (incl. round-trip de socket real e parsing do protocolo); broker Rust 11; HTTP fake 6.
- **Não provado aqui**: runtime com broker real do app e RC real (o lab usa broker fake roteando respostas fixas) — a fiação Tauri é coberta por unit/check do crate; Dolphin segue para o ciclo seguinte (T008).
