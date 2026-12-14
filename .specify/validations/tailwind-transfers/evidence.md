# Evidência — utilities Tailwind no painel de transferências (ciclo 177)

Mesmo protocolo do piloto do ciclo 153: Playwright headless (Chromium), viewport
1280×900, vite dev do worktree na porta 4174 (porta estrita, servidor próprio),
`?mock=1` com estado determinístico injetado via `window.__transfersPanel`
(snapshot com 3 linhas — vinculada/com velocidade+ETA, sem vínculo e zerada —
job em execução, concluído e falhado; screenshot do elemento `section.transfers`).
Parâmetros idênticos antes/depois; screenshots são arquivos locais de trabalho
(não versionados — a métrica abaixo é a evidência permanente).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Screenshot "antes" na base (`797b4d9`) | PNG 295×516, 27.826 bytes | PASS |
| 2 | Utilities no lugar das 6 regras scoped (`.transfers__body`, `.transfers__subtitle` ×3, `.transfers__list` ×5, `.transfers__job`, `.transfers__stop` ×2 + `:disabled`); bloco `<style>` removido | Classes: `flex flex-col gap-3`; `m-0 text-[length:var(--ds-text-small)] font-semibold`; `flex flex-col gap-2 m-0 p-0 list-none`; `flex items-center justify-between gap-2`; `min-h-11 px-3 py-2 border border-border rounded-md bg-elevated text-text cursor-pointer disabled:opacity-60 disabled:cursor-default` | PASS |
| 3 | Screenshot "depois" (worktree da fatia) + `compare -metric AE antes depois` | **0 pixels diferentes** (0); ambos 295×516 e 27.826 bytes | PASS |
| 4 | `svelte-check` / vitest painel+store+parity (20) | 0 errors; 20 passed | PASS |
| 5 | `verify.sh` completo no head | Registrado no corpo do PR no head exato | — |

**Leitura:** a conversão é pixel-idêntica porque os valores são os mesmos por
construção (escala de espaçamento do Tailwind = `--ds-space-*`; `min-h-11` = 2.75rem
= `--ds-touch-target`; cores/raio resolvidos pela ponte `@theme inline` para os
mesmos `--ds-*`; tamanho de texto via arbitrary value com a variável original).

**Resíduos `[NV]`/fora desta fatia:** utilities nos demais painéis de operação
(Status/Remote panels, overlay/install), shadcn-svelte/`cn()`, lucide-svelte e o
escopo `@source` das utilities geradas-não-usadas — próximos passos nomeados da
dívida 4 da ADR 0007 (item 3 do ROADMAP §5). Tema claro não capturado no par
(tema padrão dark; a suíte de contraste do gate cobre os dois temas).
