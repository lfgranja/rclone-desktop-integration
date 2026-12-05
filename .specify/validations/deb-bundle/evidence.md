# Evidence — deb-bundle (ciclo 046, 2026-12-05)

Venue: build local focado + CI GitHub como prova permanente (0.8).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npm ci` (se preciso) + `npm run build` + `cp -r .svelte-kit/output/client dist` + `./node_modules/.bin/tauri build --debug --bundles deb` | `Finished 1 bundle at: .../bundle/deb/rclone-desktop-integration_0.0.1-alpha_amd64.deb (5.70 MiB)` | PASS |
| 2 | `dpkg-deb -I/-c` no `.deb` | `Package: rclone-desktop-integration`, `Version: 0.0.1-alpha`, `Architecture: amd64`, `Depends: libwebkit2gtk-4.1-0, libgtk-3-0`; conteúdo com `/usr/bin/rclone-desktop` executável (27.7 MB) e ícone hicolor | PASS |
| 3 | `tauri.conf.json`: apenas `bundle.active: false → true` | diff de 1 linha no conf; `cargo fmt --check` do crate Tauri limpo | PASS |
| 4 | Gates baratos: sdd-completeness, converge-append-only, secrets | PASS (627 arquivos, 0 findings) | PASS |
| 5 | CI no head do PR (steps novos: build deb debug + upload-artifact) | a observar no head exato antes do merge | `[NV]` até o run |
| ACR | revisão independente em sessão distinta | a registrar no PR | `[NV]` até o parecer |

Observações honestas: o artefato provado é o `.deb` **debug** (rápido e suficiente para provar o pipeline de bundle); **não** instalado nesta máquina (`dpkg-deb` só inspeciona) e **não** anexado à GitHub Release — `release.yml` intacto, anexação segue decisão humana. AppImage/MSI e assinatura seguem fora de escopo.
