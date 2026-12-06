# Evidence — clean-install (ciclo 047, 2026-12-06)

Venue: build local + container descartável local; CI como prova permanente.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| Bug (sonda) | instalar `.deb` release pré-correção em Ubuntu 24.04 e abrir | janela com `asset not found: index.html` — adapter-auto não emite shell SPA em `frontendDist` | BUG CONFIRMADO (causa raiz) |
| 1 | `npm run build` com `@sveltejs/adapter-static` (fallback `index.html`, saída `dist`) | `Wrote site to "dist"`; `dist/index.html` presente sem etapa manual de cópia | PASS |
| 2 | `./node_modules/.bin/tauri build --bundles deb` (release) | `.deb` release gerado (3.410.508 B) | PASS |
| 3 | `bash scripts/ci/clean_install_probe.sh` | `INSTALL_SECONDS=271`, `TOTAL_SECONDS=277`, screenshot 102690B mean=4845 dentro do container Ubuntu 24.04 descartável; orçamento 600s (`CLEAN_INSTALL_BUDGET`) | PASS |
| 4 | Inspeção visual do screenshot do container | binário **instalado** (`/usr/bin/rclone-desktop`, sem Vite/devUrl) renderiza o painel completo; 3 entradas descobertas via IPC; degradação upstream honesta | PASS |
| 5 | `svelte-check`, Vitest, Playwright (dev inalterado), fmt Tauri, gates SDD, secrets | 0/0; 82/82; 37/37; limpo; PASS; 631/0 | PASS |
| 6 | CI no head do PR (bundle release + probe com `DEB_PATH` + artefatos) | run 47590670867 PASS 10m32s no head `ebb80a3`; run 47594577799 PASS 8m56s no head final `6e1fb1c` (merge `34eb1b1` em dev); artefatos presentes nos dois runs (`deb-bundle` release ~3.3 MB, `clean-install-screenshot` ~98 KB, `tauri-real-smoke-screenshot` ~99 KB); pós-correções local: install=385s total=393s com OCR | PASS |
| ACR | revisão independente em sessão distinta | rodada 1 `correct-with-findings` (zero blockers críticos); rodada 2 veredito final `correct` — wording SC-005 corrigido, assertiva OCR de conteúdo (`VFS Observatory|monitorad`) com cópia do screenshot mesmo em falha, timeout do apt, `DEB_PATH` absoluto/glob, devDep morta removida; revisor reexecutou o probe PASS (173s/179s) e confirmou visualmente o painel instalado **sem** o link "Design System" no menu | PASS |

Honestidade SC-005: uma corrida local de 277s está dentro do orçamento de 10 min, mas o critério formal é **mediana** ≤10 min com ≥90% sem intervenção — a mediana segue `[NV]` até repetições na CI (que agora roda o probe a cada PR/merges). O probe também fixa a imagem `ubuntu:24.04` porque o binário exige glibc 2.39 do ambiente de build (em Debian 12 ele nem inicia — limitação de portabilidade já registrada, não falha do instalador).
