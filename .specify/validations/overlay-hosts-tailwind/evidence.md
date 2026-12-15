# Evidence — overlay-hosts-tailwind (ciclo 186)

Base: `origin/dev` = `97f9889`. Branch: `feature/186-overlay-hosts-tailwind`.
Execução local na worktree própria, 2026-12-15 (UTC da sessão).
Roteiro: `test-roadmap.md` ao lado. Venue de captura: browser headless
(Playwright Chromium), viewport 1280×900, servidores vite dev próprios
em portas estritas 4174 (head do ciclo) e 4175 (base), rota `?mock=1`
com hosts semeados via `__overlayAvailabilityPanel.setHosts+refresh`
(dolphin available; nautilus needs-host-package com reason longo;
thunar not-installed oculto) e fixture de erro via
`setFailure('bridge offline')+refresh`, elemento
`[data-testid="overlay-hosts"]` (295×342 populado, 295×184 erro —
boundingBox; PNGs 295×343/295×185). PNGs fora do git
(`/tmp/opencode/hosts186-{antes,depois}-*.png`).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Capturas **antes** (base `97f9889`, porta 4175): populado escuro/claro + erro escuro, com espera de layout estável + `document.fonts.ready` | populado: 301 chars, sha256-16 `b4d91ebbeb8fa89a` (ambos os temas); erro: 100 chars, sha256-16 `1d33708d31dc3db4` | PASS |
| 2 | Conversão das 6 regras scoped → utilities + remoção do `<style>` | `grep overlay-hosts__` = 0 no componente; raiz mantém `ds-panel overlay-hosts`; `data-testid`s e globais `ds-badge` intactos; `svelte-check` 0 erros | PASS |
| 3 | Capturas **depois** (mesmos parâmetros, porta 4174) + `compare -metric AE antes depois null:` por fixture | **AE = 0 (0) nas 3 comparações**; MD5 idênticos por par (populado-escuro `ae8f2a59…`, populado-claro `a07ca848…`, erro-escuro `9e675b5d…`); textos idênticos; leitura visual do erro confere alerta e botão de retry | PASS |
| 4 | Vitest dos componentes + `npm run check` (dentro do gate) | verdes no passo 5 | PASS |
| 5 | Gate completo no conteúdo final | `bash verify.sh`: estágios fmt→vitest PASS; Playwright estourou o timeout de 60s do `webServer` no cold-start sob carga (mesma flake dos ciclos 182/185; portas livres verificadas). Subconjunto final: `svelte-check` 0 erros, vitest completo verde dentro do verify, **e2e 56/56** contra servidor aquecido desta worktree na 4173 (`reuseExistingServer`); prova cargo+playwright no head exato = CI remoto heavy do PR (tríade) | PASS (com ressalva ambiental registrada) |

Passo 6 do roadmap (CI remoto no head exato do PR + ACR independente)
é executado sobre o PR e registrado nele; verde local não substitui
check remoto.
