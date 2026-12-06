# Test Roadmap — deb-bundle (ciclo 046)

Escopo: item "bundle/instalador" (ROADMAP M6/validação, `bundle.active=false` → `true`) — artefato `.deb` instalável construído e inspecionado, anexado como artefato de CI. Fora de escopo: anexar o `.deb` à GitHub Release (`release.yml` intocado; decisão humana), AppImage/MSI, instalador assinado, auto-update.

Pré-condições: `dpkg-deb` presente, `node_modules` via `npm ci` quando ausente, `dist` materializado do output do adapter-auto (mesma técnica do smoke do ciclo 045).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Em `apps/desktop`: `npm run build`; `rm -rf dist && cp -r .svelte-kit/output/client dist`; `./node_modules/.bin/tauri build --debug --bundles deb` | termina com `Finished 1 bundle at: .../bundle/deb/rclone-desktop-integration_0.0.1-alpha_amd64.deb` | sim |
| 2 | `dpkg-deb -I <deb>` e `dpkg-deb -c <deb>` | Package/Version/Architecture coerentes; `/usr/bin/rclone-desktop` executável e ícone hicolor presentes; Depends webkit2gtk-4.1/gtk3 | sim |
| 3 | Mudança mínima em `tauri.conf.json`: apenas `bundle.active: false → true` | `git diff` de 1 linha no arquivo; `cargo check` Tauri segue verde | sim |
| 4 | Gates baratos locais (fmt/clippy Tauri se aplicável, SDD, secrets) | PASS; nenhum código de produto alterado além do conf | sim |
| 5 | CI no head do PR (steps novos: build deb + upload-artifact do `.deb`) | GREEN no head exato; artefato `deb-bundle` presente no run | sim |

Superfície: artefato de build (sem UI nova; instalador não é executado nesta máquina — inspeção `dpkg-deb` substitui a instalação).
Rollback: `bundle.active=false` + remoção dos steps; nenhum dado/estado envolvido.
