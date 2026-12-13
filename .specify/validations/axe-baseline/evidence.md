# Evidência — auditoria axe (baseline pré-R4)

Branch `feature/147-axe-baseline`; venue: Playwright headless (Chromium), webServer do `playwright.config.ts` (vite dev na 4173 do próprio processo).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 (probe) | `npm run test:e2e -- tests/e2e/accessibility.spec.ts` com log por regra | `AXE mock-panel all: serious label-content-name-mismatch x3`; `AXE design-system all: none` | FAIL (esperado — baseline) |
| 1b (nós) | Probe com dump de alvo/HTML dos nós | `.brand` (App.svelte), `button[data-testid="integration-dolphin-install"]` (visível "Ativar", aria "Instalar…"), `button[data-testid="integration-python-install"]` (idem) | FAIL (esperado) |
| 2 | Correção dos rótulos (WCAG 2.5.3): brand passa a conter o texto visível completo; verbos visíveis "Ativar"/"Desativar" entram nos `aria-label` de instalar/**e remover** da `OverlaySetup` (remoções tinham o mesmo defeito latente no estado instalado, não renderizado no mock) | 5 `aria-label` ajustados em `App.svelte`/`OverlaySetup.svelte` | PASS |
| 3 | `npm run test:e2e -- tests/e2e/accessibility.spec.ts` | `2 passed` (mock panel 13.0s, design-system 6.6s), zero violações nas duas superfícies | PASS |
| 4 | `bash verify.sh` (raiz) | Registrado no corpo do PR no head exato | — |

**Leitura:** o baseline pré-existente era quase limpo — uma única regra séria (`label-content-name-mismatch`, WCAG 2.5.3) em 3 nós, todos de rotulagem verbo×texto-visível. Nenhuma violação crítica em nenhuma superfície; `/design-system` já estava com zero violações de qualquer impacto. Este baseline é a referência "antes" para a migração Tailwind (decisão SWE Item 2).

**Resíduos `[NV]` que esta evidência NÃO cobre:** leitor de tela real, navegação por teclado além do que o axe verifica estaticamente, sessão Wayland real, FUSE real e compatibilidade Qt/KF (labs R$0 em ciclos seguintes, decisão Item 3).
