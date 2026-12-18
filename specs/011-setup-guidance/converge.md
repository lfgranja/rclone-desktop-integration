# Converge: setup-guidance (spec 011)

Registro append-only. Somente entradas datadas com delta verificável; histórico nunca é reescrito.

## 2026-12-18 · head `5241d86` · primeira entrada

Âncora: `specs/011-setup-guidance/tasks.md`, `research.md`, `contracts/`, `.specify/validations/setup-guidance/evidence.md`. Modo: reconciliação de tasks com o implementado (sem marcar `[x]` sem `[EV]`).

### Delta desta entrada

- **T004 → implementada** (estava `[ ]`): `OAuthError::PortUnavailable`, mapeamento no bridge e vocabulário TS exportado com teste de exaustividade; commit `e3d73ad`.
- **T005 → implementada** (estava `[ ]`): `resolve_close_decision` e evento registrados nos dois modos (handler, `build.rs`, capabilities); commits `ec4083c`/`a21c619`.
- Contagem após o delta: **19 de 25** tasks com `[x]` e `[EV]`.

### Parciais (não fechadas)

- **T006**: mapa de orientação fechado entregue só para os códigos de setup (`guidance.ts`); códigos OAuth vivem em `oauth_guidance.ts`, mas o mapa de setup não os cobre.
- **T020**: seam `__closePrompt` e e2e de manter/parar entregues; gating ponta-a-ponta (pergunta só com posse, adoção na abertura seguinte) sem teste de handler.
- **T022**: Independent Test da US3 na forma automatizada (e2e do modal); variante em janela real `[NV]`.

### Pendentes

- **T023**: README ainda descreve o painel como "never installs anything, starts the daemon, or writes the credential" (stale pós-spec 010).
- **T024**: gate completo no head (em execução nesta passada).
- **T025**: `validate.md` (R4) e `release.md` (R7) ainda não produzidos; esta entrada cobre apenas o converge.

### Divergências e notas

- A spec 010 foi emendada nesta branch (bloco "Emenda (spec 011)") para a pergunta de fechamento; o texto original foi preservado.
- `T008` da spec 010 (bookkeeping) segue aberto por decisão de não-dono: não edito o ciclo alheio.
- `[NV]` carregados: janela Tauri real (modal, clipboard, systemd), systemd real, login OAuth real.
