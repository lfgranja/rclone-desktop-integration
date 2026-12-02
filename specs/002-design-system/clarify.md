# Clarificações: VFS Observatory — design system e app shell

**Branch**: `002-design-system` | **Data**: 2026-12-01 | **Spec/Assessment**: [spec.md](spec.md) · [decision.md](../../.specify/assessments/design-system/decision.md)

**Input**: Ambiguidades identificadas em `spec.md`, `problem.md`, `concept.md` e no código local (`tokens.css`, `ThemeToggle.svelte`, `App.svelte`, `rclone-desktop-integration/AGENTS.md:159`).

## Objetivo

Registrar até três decisões de esclarecimento (portaria R3), uma por ambiguidade, sem reabrir a direção visual já decidida.

## Questões e Decisões

### CL001 — Onde persistir a preferência de tema

- **Questão**: O tema claro/escuro deve ser persistido no backend, em arquivo de preferências ou apenas no armazenamento local do webview?
- **Contexto**: `[EV]` `ThemeToggle.svelte` já usa `localStorage` com a chave `vfs-observatory-theme` e tolera falha de storage; a constituição VII proíbe duplicar estado operacional e limita persistência a `Preference` via `SecureFileCreator`. O tema é preferência de apresentação, não estado do rclone.
- **Opções consideradas**: (A) persistir via backend/arquivo `Preference`; (B) `localStorage` do webview, com fallback em memória; (C) não persistir.
- **Decisão**: Opção B. O tema fica em `localStorage` sob `vfs-observatory-theme`; se o storage falhar, a sessão atual ainda alterna e o padrão escuro permanece. Nenhum arquivo de backend, segredo ou estado operacional é criado.
- **Racional**: é uma preferência puramente visual, local ao dispositivo; evita I/O de backend e preserva a regra de que o estado operacional pertence ao rclone.
- **Impacto**: `spec.md` FR-006/FR-015 e edge case "storage indisponível"; `plan.md` registra que a única persistência nova é a chave de tema.
- **Status**: resolvido

### CL002 — Como verificar acessibilidade sem capturas nesta wave

- **Questão**: A conformidade WCAG 2.2 AA será declarada por inspeção visual, por capturas obrigatórias ou por testes determinísticos de DOM/estilo?
- **Contexto**: `[EV]` não há capturas nem medição de contraste no worktree; a feature não pode adicionar dependências de auditoria (ex.: axe). A stack já possui Vitest SSR/componentes e Playwright.
- **Opções consideradas**: (A) declarar conformidade por revisão manual; (B) exigir capturas visuais como gate desta wave; (C) verificar por testes determinísticos de DOM/estilo (nomes acessíveis, alvos, foco, mídia reduzida, contraste calculado) e registrar capturas como evidência complementar posterior.
- **Decisão**: Opção C. Os testes cobrem semântica, nomes, alvos, foco, `aria-pressed`, redução de movimento e contraste calculado a partir dos tokens; capturas em browser/Tauri ficam como pendência `[NV]`, não como substituto de teste.
- **Racional**: mantém a verificação reproduzível e sem novas dependências, sem transformar ausência de captura em aprovação implícita.
- **Impacto**: `spec.md` SC-004/SC-005/SC-007; `plan.md` Test Strategy; `tasks.md` T019/T020; `analyze.md` F002.
- **Status**: resolvido

### CL003 — Tailwind v4 versus CSS puro

- **Questão**: Esta feature deve introduzir Tailwind v4 para cumprir a stack/ADR 0001, ou formalizar a camada CSS puro já existente?
- **Contexto**: `[EV]` `AGENTS.md:159` registra "no Tailwind plugin yet (deferred)"; `[EV]` `package.json` não tem Tailwind; `[EV]` `tokens.css`/`base.css`/`components.css` já são a camada real. A direção do operador proíbe novas dependências e Tailwind nesta feature.
- **Opções consideradas**: (A) introduzir Tailwind v4 agora; (B) formalizar CSS puro e registrar a divergência como dívida de conformidade; (C) remover a menção a Tailwind da stack/ADR (fora de escopo).
- **Decisão**: Opção B. A feature formaliza a camada CSS puro com tokens; a divergência com a stack/ADR 0001 é registrada como risco de conformidade pré-existente, sem nova dependência e sem alterar ADRs nesta wave.
- **Racional**: cumpre a autorização da feature, evita uma migração de styling não especificada e mantém a evidência honesta sobre a stack.
- **Impacto**: `plan.md` Constitution Check (ressalva), Risks R-01; `analyze.md` F004; `spec.md` FR-015 e Assumptions.
- **Status**: resolvido

## Resumo de Atualizações nos Artefatos

| Artefato | Seção/Item | Atualização aplicada | Referência |
|----------|------------|----------------------|------------|
| spec.md | FR-006, FR-015, edge cases, Assumptions | Tema em `localStorage`; nenhuma persistência operacional | CL001 |
| spec.md | SC-004, SC-005, SC-007; plan/tasks | Verificação determinística de acessibilidade; capturas como pendência | CL002 |
| spec.md | FR-015, Assumptions; plan/analyze | CSS puro formalizado; divergência Tailwind registrada | CL003 |

## Pendências Remanescentes

- `[NV]` Capturas reais em browser/Tauri e medição de contraste em webview, a executar na verificação (T019/T020).
- `[NV]` Disponibilidade das fontes Noto no ambiente de execução.
- `[EV]`/risco Dívida de conformidade Tailwind frente à stack/ADR 0001, sem resolução nesta feature.

## Notas

- Nenhum item desta clarificação reabre a direção VFS Observatory, a paleta MDMV ou os dez estados canônicos.
- Itens `[NV]` não foram promovidos a `[EV]` por inferência.
