# Evidência — ciclo 105 (broker no app + menu Nautilus)

- **Head**: ver PR (gate pinado no head exato).
- **Lab**: `scripts/ci/nautilus_menu_validate.sh` PASS em container Ubuntu 24.04 (Nautilus real + extensão real + broker fake com log):
  - positivo: menu de contexto mostra "Atualizar listagem" (ativa) e "Copiar link público" (desabilitada, conforme o fake) — `menu-withbroker.png` (inspeção visual direta, 2026-12-11);
  - negativo: sem broker, o mesmo gesto não mostra os itens — `menu-nobroker.png`;
  - a requisição `MENU_ITEMS` do arquivo de demo foi registrada pelo broker fake durante o run (asserção interna do lab; log não versionado).
- **Testes**: Python 29 OK (incl. round-trip de socket real e parsing do protocolo); broker Rust 11; HTTP fake 6.
- **Não provado aqui**: runtime com broker real do app e RC real (o lab usa broker fake roteando respostas fixas) — a fiação Tauri é coberta por unit/check do crate; Dolphin segue para o ciclo seguinte (T008).

## Dolphin (ciclo 106, T008 + metade Dolphin de T001/T011)

- **Lab**: `scripts/ci/dolphin_menu_validate.sh` PASS em container Fedora 45 (Dolphin real + plugins overlay/ação construídos da árvore + broker fake com log):
  - positivo: menu de contexto mostra "Atualizar listagem" (ativa) e "Copiar link público" (desabilitada, conforme o fake) — `dolphin-menu-withbroker.png` (inspeção visual direta, 2026-12-11); broker registrou `MENU_ITEMS` para o arquivo de demo;
  - negativo: sem broker, o mesmo gesto não mostra os itens — `dolphin-menu-nobroker.png`.
- **Registro**: factory via `K_PLUGIN_FACTORY_WITH_JSON` + `registerPlugin` (o atalho de classe única foi abandonado após erro de moc no container — ver `rcloneactionplugin.cpp`); metadata com `MimeTypes`/`ServiceTypes` dentro de `KPlugin` (formato dos plugins shipped). Click-through do item REFRESH assertido no log do broker pelo lab.
- **Não provado aqui**: probe C++ dedicado (T010 segue aberta por esta metade — o lab GUI cobre `actions()` ponta a ponta); runtime com broker+RC reais (fake roteia respostas fixas); Wayland real.

## Probe C++ (ciclo 107, T010)

- `shell_integration/dolphin/probe/action_probe.cpp`: carrega o `.so` via `QPluginLoader` + factory, chama `actions()` contra um broker fake em `QThread` própria (o round-trip síncrono do plugin faminto uma_thread única) e dispara o item REFRESH verificando o verbo no log do fake. Asserções: exatamente 2 ações, REFRESH ativa, PUBLICLINK desabilitada conforme o fake, verbo `REFRESH` observado.
- Execução: estágio `PROBE_OK` do `dolphin_menu_validate.sh` (Fedora 45, offscreen) no run verde do ciclo 107 — saída `ACTION_PROBE_OK` no log do lab.
- Achado do probe: comparação de rótulo acentuado com `QLatin1String` nunca casa (UTF-8) — corrigido para `QStringLiteral` no probe; o plugin já usava `QStringLiteral`.
