# Evidence — bundle-metadata (ciclo 053, 2026-12-06)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Fonte 1024×1024 desenhada (anel `#38BDF8` sobre `#071018` + "VFS" Noto Sans Bold) + `./node_modules/.bin/tauri icon <fonte> -o apps/desktop/src-tauri/icons` | conjunto padrão gerado (`icon.png` 512×512, 32/64/128/128@2x, `icon.icns`, `icon.ico`, logos quadrados); removidos `android/`/`ios/` (target é só deb) | PASS |
| 2 | `tauri.conf.json`: lista de ícones padrão + `category: Utility` + `shortDescription`/`longDescription` | JSON válido; build Tauri aceita a configuração (passo 3) | PASS |
| 3 | `tauri build --debug --bundles deb` (em `apps/desktop`) + `dpkg-deb -I/-c` | `Finished 1 bundle ... (5.74 MiB)`; **Description preenchida** ("VFS Observatory — rclone status panel" + parágrafo longo); conteúdo com ícones hicolor 32×32, 128×128 e 256×256@2 e `.desktop` | PASS |
| 4 | Gates baratos (SDD, secrets) | converge-append-only/sdd-completeness PASS; secrets 645/0 findings | PASS |
| 5 | CI no head do PR (bundle release + instalação limpa inalterados) | runs 47656781074 (head `4566c7b`) e 47657912576 PASS 9m38s no head final `189b948` (merge `e48eb4c` em dev); artefato `deb-bundle` baixado e inspecionado pela ACR nas duas rodadas: Description verbatim do conf, ícones hicolor 32/128/256@2 com md5 idênticos aos arquivos do repo, `.desktop` com `Categories=Utility;` e `Comment=` = shortDescription | PASS |
| ACR | revisão independente em sessão distinta | rodada 1 `correct-with-findings` (zero blockers): dimensões conferem com os nomes, `icon.ico` (6 entradas) e `icon.icns` (12) parseiam inteiros, android/ios ausentes, escopo honesto (debug provado × release anexada pendente de decisão humana); lows documentais corrigidos; rodada 2 veredito final `correct` | PASS |

O ícone era um placeholder 1×1 de 70B do scaffold: o `.deb` instalava ícone invisível e `Description: (none)` (apontado pela ACR do ciclo 046 e confirmado por `dpkg-deb`). A fonte 1024 é gerada programaticamente (sem asset externo novo); os PNGs gerados são assets versionados no padrão Tauri.
