# Spike T001 — caminho do destino da cópia (spec 006, ciclo 128)

Pergunta: o destino da cópia é escolhido por chooser nativo de cada shell ou
no aplicativo, dentro do orçamento de menu (≤100 ms só de cache, zero RC na
montagem)?

Evidência:

- Nenhum plugin de diálogo existe na árvore: `grep dialog` em
  `apps/desktop/package.json`, `apps/desktop/src-tauri/Cargo.toml` e
  `libs/*/Cargo.toml` = ausente (2026-12-12) `[EV]`.
- O broker estaciona a seleção e responde `PICKER_REQUIRED` de imediato;
  a montagem de menu lê só o cache de capacidades app-side (testes do
  broker com contador de RC = 0 na montagem, padrão herdado da spec 005)
  `[EV]`.
- O picker no app já está entregue (T007, ciclo 127): modal com campo de
  caminho local validado app-side, confirmação explícita de sobrescrita,
  nenhum destino persistido nem transmitido pelo plugin `[EV]`.
- Labs reais dos dois managers com o item novo em menu (2026-12-12):
  `nautilus_menu_validate` PASS e `dolphin_menu_validate` PASS
  (menu visível com broker, ausente sem broker; screenshots em
  `/tmp/opencode/{nautilus,dolphin}-menu-lab/`, fora do git) `[EV]`.

Decisão do spike: **picker no aplicativo (FR-003) é o caminho especificado e
suficiente**; chooser nativo por shell não é adotado — cada shell pagaria um
diálogo próprio sem ganho demonstrado sobre o picker do app, e o orçamento
de menu permanece só-cache por construção. Reabrir só se evidência de lab
provar chooser nativo dentro do orçamento com ganho observável.
