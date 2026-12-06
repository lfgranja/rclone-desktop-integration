# Evidence — deb-bundle (ciclo 046, 2026-12-05)

Venue: build local focado + CI GitHub como prova permanente (0.8).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npm ci` (se preciso) + `npm run build` + `cp -r .svelte-kit/output/client dist` + `./node_modules/.bin/tauri build --debug --bundles deb` | `Finished 1 bundle at: .../bundle/deb/rclone-desktop-integration_0.0.1-alpha_amd64.deb (5.70 MiB)` | PASS |
| 2 | `dpkg-deb -I/-c` no `.deb` | `Package: rclone-desktop-integration`, `Version: 0.0.1-alpha`, `Architecture: amd64`, `Depends: libwebkit2gtk-4.1-0, libgtk-3-0`; conteúdo com `/usr/bin/rclone-desktop` executável (27.7 MB) e ícone hicolor | PASS |
| 3 | `tauri.conf.json`: apenas `bundle.active: false → true` | diff de 1 linha no conf; `cargo fmt --check` do crate Tauri limpo | PASS |
| 4 | Gates baratos: sdd-completeness, converge-append-only, secrets | PASS (627 arquivos, 0 findings) | PASS |
| 5 | CI no head do PR (steps novos: build deb debug + upload-artifact) | run 47583561075 PASS 5m38s no head `7fce2e8`; run 47584615743 PASS 5m37s no head final `d5929c3` (merge `7e01225` em dev); artefato `deb-bundle` presente nos dois runs (41.847.229 B e 41.846.533 B de zip; `.deb` de 42.150.452 B — maior que os 5.70 MiB locais porque o runner não tem o `~/.cargo/config.toml` do autor com `strip="debuginfo"`/`target-cpu=native`); revisor baixou o artefato e revalidou `dpkg-deb -I/-c` | PASS |
| ACR | revisão independente em sessão distinta | 2 rodadas `correct-with-findings`, zero blockers; médio corrigido antes do merge: `bundle.targets=["deb"]` explícito (default do Tauri 2 é `All` — build puro tentaria rpm/pacman/AppImage), upload fail-closed (`if-no-files-found: error`), guarda `npm ci` no step do bundle, drift do ROADMAP corrigido; rodada 2 confirmou o delta + run final com artefato | PASS |

Observações honestas: o artefato provado é o `.deb` **debug** (rápido e suficiente para provar o pipeline de bundle); **não** instalado nesta máquina (`dpkg-deb` só inspeciona) e **não** anexado à GitHub Release — `release.yml` intacto, anexação segue decisão humana. AppImage/MSI e assinatura seguem fora de escopo.
