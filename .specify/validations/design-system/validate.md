# Validação de Entrega — design-system (VFS Observatory)

- **Slug**: `design-system`
- **Data**: 2026-12-02
- **Status**: em execução; **R4 não emitido**

- **Atualização R4 (2026-12-17)**: **R4 emitido pelo SWE** com ressalvas nomeadas na seção "Aprovação R4 (SWE)" ao final; a linha de Status/Veredito acima é o estado anterior, preservado como histórico.
- **Resultado R4**: **PENDENTE** — nenhuma aprovação é inferida de testes parciais ou capturas locais

## Cobertura observada

| Área | Evidência | Status |
|---|---|---|
| FR-001–FR-005 (tokens, shell, tema, responsivo) | `npm run check`, testes de componente, capturas desktop/mobile | PARTIAL `[EV]`; 320 px e webview Tauri `[NV]` |
| FR-006–FR-012 (estados, espectro, filtros, stale, remotes) | Vitest 21/21, Playwright 12/12, `docs/design-system/*.webp` | PARTIAL `[EV]`; RC real `[NV]` |
| FR-013–FR-016 (guia vivo, acessibilidade, reduced motion) | teste do guia + skip link e2e, revisão visual, CSS de reduced-motion | PARTIAL `[EV]`; auditoria axe/contraste medido `[NV]` |
| SC-001–SC-008 | contagens e capturas parciais; nenhuma matriz completa | `[NV]` |

## Bloqueios para R4

1. CI PASS em #190 (run 46807136302, head `422ac60`) e #192; o `verify.sh` local não foi executado por colisão de porta. CI verde não emite R4.
2. Auditoria de contraste WCAG 2.2 AA e teclado em todos os controles ainda não executada formalmente.
3. Captura da janela Tauri real e **captura visual** em 320 px permanecem `[NV]`; o e2e de 320 px passa e as capturas atuais são Chromium headless com mock.
4. R6 (`tasks-toissues`) e a marcação B9 das tarefas não foram executados.
5. Nenhum release/deploy foi executado.

**Encerramento:** `validate.md` é um registro de evidência parcial, não um atestado R4. A promoção `dev → main` continua decisão humana.

## Aprovação R4 (SWE) — 2026-12-17

- **Decisão**: R4 emitido pelo SWE (operador) em 2026-12-17, na entrevista de clarify (opção A do item D8). Autoridade: constituição (gate R4) + `AGENTS.md`.
- **Ressalvas nomeadas (condições em aberto, não bloqueiam esta assinatura)**: exploração manual completa com leitor de tela; temas não-Adwaita; list view. (axe, contraste AA, reflow 320 px e sessão Orca com o SWE já são `[EV]`.)
- **Não inferido**: nenhuma aprovação além do R4 aqui assinado; os itens `[NV]` acima continuam `[NV]` até evidência datada.
