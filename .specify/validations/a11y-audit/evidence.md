# Evidência — a11y-audit (002)

- **Data**: 2026-12-16
- **Head**: passos 1–2 no head `origin/dev = 76143e3` (suítes pré-existentes, código idêntico); passo 3 no head da branch `8d5a2e0` (worktree `a11y-evidence`, `docs/203-a11y-evidence`), onde o teste novo existe.
- **Ambiente**: Fedora 44; Playwright 1.65.1; Chromium instalado em `~/.cache/ms-playwright`; dev server Vite 6.4.6 em `127.0.0.1:4173` (porta estrita, sem squatter).

## Passo 1 — contraste e axe

Comando: `npm --prefix apps/desktop run test:e2e -- tests/e2e/contrast.spec.ts tests/e2e/accessibility.spec.ts`

```text
12 passed (1.1m)
```

Cobertura: 10 testes de contraste de tokens (5 critérios × tema dark/light: texto 4.5:1 em todas as superfícies, brand/accent como texto e UI, ink em botões preenchidos, anel de foco ≥3:1, badges de estado com texto AA + indicador de tom ≥3:1) e 2 de axe (painel mock e rota `/design-system`, zero violações).

## Passo 2 — 320 px

Comando: `npm --prefix apps/desktop run test:e2e -- tests/e2e/design_system.spec.ts tests/e2e/remotes.spec.ts -g 'mobile layout has no horizontal overflow|keeps the remote name readable'`

```text
2 passed (1.0m)
```

Cobertura: `scrollWidth <= innerWidth + 1` no painel em 320×844; nome do remote legível e ações agrupadas em 320×800.

## Passo 3 — novo teste: guia `/design-system` em 320 px

Arquivo: `apps/desktop/tests/e2e/design_system.spec.ts` (novo caso). Comando e saída:

```text
$ npm --prefix apps/desktop run test:e2e -- tests/e2e/design_system.spec.ts -g 'design-system route has no horizontal overflow'
1 passed (53.1s)  design-system route has no horizontal overflow at 320px
```

## Passo 4 — leitor de tela real (Orca): BLOCKED

Tentativa: `xvfb-run` + `dbus-run-session` + `/usr/libexec/at-spi-bus-launcher`, Chrome headed na rota `/design-system` e `orca --replace --debug-file`. O Orca inicia, mas o arquivo de debug fica **vazio** (nenhum anúncio capturado); o único erro registrado é de desligamento (`atspi_error: Connection is closed`). A primeira tentativa, sem o at-spi-bus-launcher, falhou com `AT-SPI: Couldn't connect to accessibility bus`. Interpretar a fala real do Orca exige uma sessão interativa com o SWE.

## Leitura e limites

- **Fecha**: contraste medido nos dois temas, reflow em 320 px (painel, remotes e guia) e auditoria axe das duas rotas como `[EV]` automatizados.
- **Continua `[NV]`**: leitor de tela real (Orca) e julgamento manual; temas não-Adwaita; list view dos overlays.
- **Limite**: axe e a matemática de tokens cobrem regras determinísticas, não a experiência completa de um usuário de leitor de tela.
