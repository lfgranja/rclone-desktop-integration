# Test Roadmap — clean-install (ciclo 047)

Escopo: SC-005 (instalação limpa até primeiro estado real ≤10 min) + bug `asset not found: index.html` no binário release. Correção: `@sveltejs/adapter-static` com fallback SPA emitindo `dist/` (o `frontendDist` do Tauri). Fora de escopo: AppImage/MSI, assinatura, metadados de usuário final do pacote, estado fork contra daemon real.

Pré-condições: Docker com imagem `ubuntu:24.04` disponível (pull se ausente), rede para apt dentro do container, `dpkg-deb` no host para inspeção.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `npm --prefix apps/desktop run build` | `apps/desktop/dist/index.html` existe (adapter-static, fallback SPA) sem etapa manual de cópia | sim |
| 2 | `./node_modules/.bin/tauri build --bundles deb` (release) em `apps/desktop` | `.deb` release gerado; binário embute o frontend (`dist`) | sim |
| 3 | `bash scripts/ci/clean_install_probe.sh` (builda se `DEB_PATH` ausente) | container descartável: apt install do `.deb` + deps OK, `/usr/bin/rclone-desktop` e `.desktop` presentes, `INSTALL_SECONDS`/`TOTAL_SECONDS` impressos e < 600, app instalado vivo sob Xvfb, screenshot do painel (tamanho/mean em faixa) copiado para `$SMOKE_OUT` | sim |
| 4 | Inspeção visual do screenshot do container | painel VFS Observatory renderizado pelo binário **instalado** (sem Vite/devUrl), entradas descobertas, degradação upstream honesta | manual (agente) |
| 5 | Suítes: `cargo test` Tauri? (inalterado) + `npm run check` + `test:unit` + `test:e2e` (dev segue via Vite) + gates SDD/secrets | verdes; smoke do ciclo 045 continua passando sem o truque de cópia | sim |
| 6 | CI no head do PR: bundle step vira release; step novo roda o probe com o `.deb` já construído (`DEB_PATH`) e sobe o screenshot | GREEN no head exato + artefatos `deb-bundle` e screenshot presentes | sim |

Superfície: instalador `.deb` + janela Tauri instalada em container.
Rollback: reverter adapter-static→adapter-auto + config; remover script/steps. Nenhum estado persistido envolvido.
