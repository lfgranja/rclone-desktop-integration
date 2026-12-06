# Test Roadmap — bundle-metadata (ciclo 053)

Escopo: metadados de usuário-final do pacote `.deb` — ícone real (fonte 1024 gerada + `tauri icon`) e `category`/`shortDescription`/`longDescription` no `tauri.conf.json`. Fora de escopo: assinatura, AppImage/MSI, anexar à release publicada, mudança de código.

Pré-condições: ImageMagick + fonte Noto Sans Bold no host; `dpkg-deb` para inspeção.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Gerar fonte 1024×1024 e `./node_modules/.bin/tauri icon <fonte> -o apps/desktop/src-tauri/icons` | conjunto padrão gerado (`icon.png` 512×512, 32/64/128/128@2x, icns, ico); remover `android/`/`ios/` não usados pelo target deb | sim |
| 2 | Atualizar bloco `bundle` do conf (targets deb, lista de ícones, metadados) | JSON válido; `cargo check` Tauri segue verde (conf não afeta runtime) | sim |
| 3 | `tauri build --debug --bundles deb` (em `apps/desktop`, com `dist` do build) + `dpkg-deb -I/-c` | `Description` preenchida com short/long; conteúdo com ícones dimensionados pousando no pacote (32/128/256@2 — os demais tamanhos gerados ficam fora da lista do conf e não embarcam) e `.desktop` com `Categories=Utility;` | sim |
| 4 | Gates baratos: fmt Tauri (conf não é Rust), SDD, secrets | PASS; ícones binários são assets versionados (padrão Tauri) | sim |
| 5 | CI no head do PR (bundle release + instalação limpa inalterados) | GREEN no head exato; artefato `deb-bundle` com o novo ícone/metadados | sim |

Superfície: artefato `.deb` + entrada de menu do sistema (`.desktop`).
Rollback: restaurar o bloco `bundle` anterior e o `icon.png` placeholder; nenhum comportamento de runtime muda.
