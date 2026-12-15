# Test roadmap — eta-humano (ciclo 180)

Escopo: humanizar o ETA do painel de transferências (spec 006, FR-006) —
hoje `TransfersPanel` renderiza `~${eta_seconds}s` cru (ex.: `~3700s`).
Helper puro novo `formatEta` em `lib/components/transfersFormat.ts`:
`<=0`/ausente/não-finito → `null` (omitido, sem número fabricado);
`<60s` → `~{s}s` (inalterado); `<1h` → `~{m}m{ss:02d}`; `<24h` → `~{h}h{mm:02d}`;
`>=24h` → `~{d}d{hh:02d}h`. Subproduto documental: linha do `README.md` no
`AGENTS.md` (reescrito como produto no ciclo 179). Sem mudança de DTO/store/RC.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Captura **antes**: vite dev da worktree (porta estrita 4174, processo próprio), Playwright headless Chromium, rota `?mock=1`, screenshot do elemento do painel de transferências (viewport 1280×900) | PNG base salvo fora do git (`/tmp/opencode/`) | Sim |
| 2 | Spec unitária nova `transfersFormat.spec.ts` (RED antes do helper) | tabela: 1→`~1s`, 42→`~42s`, 59→`~59s`, 60→`~1m00`, 65→`~1m05`, 600→`~10m00`, 3599→`~59m59`, 3600→`~1h00`, 3725→`~1h02`, 86399→`~23h59`, 86400→`~1d00h`, 90061→`~1d01h`; 0/0.5/61.9/-5/undefined/NaN/±Infinity→`null` | Sim |
| 3 | Implementar `formatEta` + fiação em `describeTransfer` (só entra `parts` se não-nulo); caso `eta_seconds: 3725` no spec do painel | unit verde; painel contém `~1h02` e mantém `~3s` no caso existente | Sim |
| 4 | Captura **depois** (mesmos parâmetros do passo 1) + `compare -metric AE antes depois null:` | AE=0 na fixture mock vazia; par semeado via `__transfersPanel.setSnapshot+refresh` prova o texto novo (`~3725s`→`~1h02`) com pixels divergindo só no ETA longo | Sim |
| 5 | `npm --prefix apps/desktop run check` + unit focado nos dois specs | svelte-check limpo; vitest verde | Sim |
| 6 | `bash verify.sh` na worktree (gate completo local) | PASS (fmt/clippy/nextest/deny/audit/python/docs/npm/check/vitest/playwright/secrets) | Sim |
| 7 | CI remoto no head exato do PR + ACR independente (contexto limpo) | checks verdes observados ao vivo; ACR sem blocker determinístico | Sim/Não (revisor) |

Pré-condições: porta 4174 livre (servidor próprio, `--strictPort`); porta 4173
livre para o Playwright do passo 6 (`reuseExistingServer` — conferir squatter).
Rollback: reverter o merge do PR (apresentação apenas; sem DTO/dados).
VENUE: browser headless + servidor próprio em background (Anexo B via 1);
nunca o browser do operador.
