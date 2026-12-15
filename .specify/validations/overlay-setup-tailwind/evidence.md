# Evidence — overlay-setup-tailwind (ciclo 182)

Base: `origin/dev` = `5dde76c`. Branch: `feature/182-overlay-setup-tailwind`.
Execução local na worktree própria, 2026-12-15 (UTC da sessão).
Roteiro: `test-roadmap.md` ao lado. Venue de captura: browser headless
(Playwright Chromium), viewport 1280×900, servidores vite dev próprios
em portas estritas 4174 (head do ciclo) e 4175 (base), rota `?mock=1`,
elemento `[data-testid="overlay-setup"]` (295×669) após o mock popular
(`integration-dolphin` visível). PNGs fora do git
(`/tmp/opencode/overlay182-{antes,depois}-{escuro,claro}.png`).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Capturas **antes** (base `5dde76c`, porta 4175): escuro (default) e claro (`localStorage vfs-observatory-theme=light` via init script) | texto do painel 564 chars, sha256-16 `ab3f95a47386e044` nos dois temas; caixa 295×669; PNGs 53.050 B (escuro) / 51.663 B (claro) | PASS |
| 2 | Conversão das 8 regras scoped → utilities (mapa no commit) + remoção do `<style>`; subproduto `svelte.config.js` | `grep overlay-setup__` = 0 no componente; nenhum `data-testid` alterado; classes globais `ds-*` intactas | PASS |
| 3 | Capturas **depois** (mesmos parâmetros, porta 4174) + `compare -metric AE antes depois null:` por tema | **AE = 0 (0) nos dois temas**; MD5 idênticos por par (escuro `db8b6cff…`, claro `069f062e…`); texto idêntico (sha256-16 `ab3f95a47386e044`) — fecha também o resíduo de tema claro do par do ciclo 177 para este painel | PASS |
| 4 | `npm run check` (svelte-check) + vitest dos componentes | svelte-check 0 erros; suítes verdes dentro do gate completo do passo 5 | PASS |
| 5 | `bash verify.sh` na worktree (gate completo local) | 1ª execução: timeout de 60s do `webServer` do Playwright no cold-start do vite (portas 4173–4175 verificadas livres, sem squatter); e2e isolado verde (56/56) e reexecução completa: **verify: PASS** (secrets 944 scanned, 0 findings) | PASS |

Nota de escopo: `.specify/feature.json` é estado local **não rastreado**
(`git ls-files` vazio) — atualizado apenas no checkout principal
(`specs/007-platform-installers` → `specs/008-readme-rewrite`); não faz
parte do diff deste PR. Passo 6 do roadmap (CI remoto no head exato +
ACR independente) é executado sobre o PR e registrado nele; verde local
não substitui check remoto.
