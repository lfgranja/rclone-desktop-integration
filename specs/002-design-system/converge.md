# Convergência: VFS Observatory — design system e app shell

**Branch**: `002-design-system` | **Data inicial**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: Evidências locais do ciclo (assessments, spec/plan/tasks/checklists, decisões e pendências)

> **APPEND-ONLY (obrigatório)**: este registro é somente de acréscimo.
> **Nunca renumerar, apagar, reordenar ou reescrever entradas anteriores.**
> Correções históricas devem ser registradas como uma nova entrada que referencie a entrada anterior.

## Estado Atual

- **Status**: em andamento (pacote SDD documental fechado; implementação/testes/capturas não executados nesta wave)
- **Resumo**: assessments `intake`/`research`/`problem`/`concept`/`decision` com `Veredito: go` (R1), `spec.md` (3 histórias, 16 FRs, 8 SCs), `clarify.md` (CL001–CL003), checklist (28 itens `[x]`), `plan.md`, `tasks.md` (T001–T020, test-first, DAG) e `analyze.md` (`APROVADO COM RESSALVAS`, F001–F004 aceitos). `PRODUCT.md` e `DESIGN.md` são escritos como SSOT do produto e do sistema visual.
- **Pendências abertas**: R6 (`tasks-toissues`) não executado; testes/gates não executados; capturas e contraste em browser/Tauri `[NV]`; dívida de conformidade Tailwind (R-01/F004) sem ciclo próprio.

## Entradas de Convergência

### [2026-12-01] C001 — Fechamento do pacote SDD da feature 002

- **Tipo**: decisão/evidência
- **Contexto**: A direção **VFS Observatory** e a implementação visual já existiam no worktree `feature/028-design-system` (arquivos não commitados), mas `specs/002-design-system/spec.md` ainda era o template e não havia `PRODUCT.md`/`DESIGN.md`, testes dedicados ao guia, nem evidência de contraste/captura. Esta wave formaliza o contrato visual sem editar código de aplicação, sem executar testes/gates e sem tocar `specs/001`, `AGENTS.md`, `ROADMAP.md` ou `OBJETIVO.md`.
- **Decisão/Registro**: Registrar o fechamento do pacote SDD da feature `002-design-system` com a direção VFS Observatory como extensão do design system MDMV ratificado: tokens `--ds-*` como contrato, CSS base/componentes, shell rail/workspace/aside, dez estados canônicos com cor+ícone+texto, espectro, filtros, remotes, tema escuro padrão/claro persistido e guia vivo em `/design-system`. A feature é declarada pronta para R6 e para a implementação test-first; nenhuma evidência de teste ou captura é antecipada.
- **Evidência local**:
  - `[EV]` Leitura de `apps/desktop/src/lib/styles/{tokens,base,components}.css`, `lib/design/{states.ts,ThemeToggle.svelte}`, `lib/components/{StatusBar,StatusTile,StateSpectrum,RemoteManager}.svelte`, `App.svelte`, `routes/+layout.svelte`, `routes/design-system/+page.svelte`, `app.html`, `package.json`, `vite.config.ts`.
  - `[EV]` `AGENTS.md:159`: "no Tailwind plugin yet (deferred)".
  - `[EV]` `~/development/MDMV/DESIGN/DESIGN.md` e módulos 01, 02, 05, 06, 10, 11: marca, cores, double-bezel, movimento e acessibilidade ratificados.
  - `[EV]` `.specify/assessments/design-system/decision.md`: `Veredito: go`.
  - `[EV]` `clarify.md`: 3 decisões resolvidas (CL001 tema local; CL002 a11y determinística; CL003 CSS puro/tailwind registrado).
  - `[EV]` `analyze.md`: ANL001–ANL012 verificados; F001 (fonte/fallback), F002 (evidência visual), F003 (320 px), F004 (Tailwind) aceitos; `APROVADO COM RESSALVAS`.
  - `[EV]` `tasks.md`: T001–T020, test-first por história, arestas `Bloqueado por:` anteriores, DAG acíclico por inspeção documental.
  - `[NV]` Nenhum teste, build, lint, gate, captura de tela ou comando git foi executado nesta wave; contraste, fontes reais e comportamento em 320 px seguem não observados.
- **Impacto**: A feature passa a ter cadeia rastreável (assessments → spec → clarify → plan → checklist → tasks → analyze) e SSOT de produto/design. Nenhum arquivo de código de aplicação, spec 001, AGENTS/ROADMAP/OBJETIVO ou ADR foi alterado; nenhuma issue, release ou deploy foi criado. A divergência Tailwind permanece registrada como dívida (R-01/F004), não como decisão nova.
- **Pendências**: R6 não executado; T019/T020 (a11y, capturas, contraste, 320 px) não executados; `[NV]` mantidos; `PRODUCT.md`/`DESIGN.md` devem ser alinhados ao resultado observado após as capturas.

### [2026-12-02] C002 — implementação do design system e evidência observada

- **Tipo**: implementação/evidência.
- **Contexto**: o pacote de especificação 002 foi materializado; a implementação em `apps/desktop/src/{App.svelte,lib/styles,lib/design,lib/components,routes/design-system}` entregou tokens, base/componentes, shell, estados, espectro, filtros, remotes, tema e guia vivo. Os testes planejados em `tasks.md` foram consolidados em arquivos reais: `lib/design/tests/states.spec.ts`, `lib/components/tests/status_panel_design.spec.ts` e `routes/design-system/tests/design_system.spec.ts`, além do e2e `tests/e2e/design_system.spec.ts`; os nomes antigos de T001/T010/T016 permanecem como plano, não como arquivos criados.
- **Evidência `[EV]`**: `npm run check` 0 erros/0 warnings (231 arquivos); Vitest 8 arquivos/21 testes; Playwright 10/10 em porta isolada; capturas em `docs/design-system/{observatory-dark,observatory-light,observatory-mobile,living-guide}.webp`; gates SDD (`sdd-completeness`, `work-order-dag`, `task-id-uniqueness`, `converge-append-only`, `secrets-hygiene`) PASS. O gate `verify.sh` completo e o R4 dependem do CI no head do PR.
- **Impacto**: P1–P3 têm implementação e evidência visual; contraste medido, leitor de tela, 320 px formal e janela Tauri real seguem `[NV]`. T001–T020 não foram marcados; R6 não foi executado; R4/R7/deploy não foram emitidos.
- **Pendências**: CI/R4/R7, auditoria de contraste/teclado, captura Tauri real, R6 e eventuais correções de densidade em 320 px.

### [2026-12-02] C003 — fechamento pós-promoção

- **Tipo**: correção/evidência.
- **Contexto**: #190 mesclado em `9bc61a7`; #191 reconciliou `main → dev` em `84c0ac9`; #192 foi promovido por humano em `7cb3399` (2026-12-02T10:03Z). A correção final alinha `STATE`/`ROADMAP`/`release`/`validate`, registra Playwright 12/12, adiciona skip link ao guia vivo e carrega o tema antes do paint via `apps/desktop/static/theme-init.js`; `ThemeToggle` passa a ler o DOM para não perder o clique após reload.
- **Evidência `[EV]`**: CI #190 run 46807136302 (head `422ac60`) PASS; #191 run 46807864855; #192 runs 46808401672/46808423569. Local: `npm run check` 231 arquivos/0 erros; Vitest 8 arquivos/21 testes; Playwright 12/12 em porta isolada; gates SDD + secrets PASS.
- **Impacto**: a documentação não declara mais 100% do design system nem âncoras antigas de `main`; a navegação por teclado do guia tem skip link e o tema salvo não pisca escuro antes do paint. R4/R7/deploy continuam `[NV]`.
- **Pendências**: auditoria axe/contraste medido, captura Tauri real, R6, R4 e R7.
