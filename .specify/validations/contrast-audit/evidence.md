# Evidência — contraste AA dos tokens (ciclo 078)

- **Roteiro**: [test-roadmap.md](test-roadmap.md)
- **Base**: `origin/dev` (`afe8ae4`) · **Branch**: `feature/078-a11y-contrast-audit`

| Passo | Comando/ação | Saída observada | PASS/FAIL | Captura |
|-------|--------------|-----------------|-----------|---------|
| 1 | Vitest do utilitário | 6/6 | PASS | terminal |
| 2 | Playwright da matriz | antes da correção: 1 falha (dark text-muted em elevated = 4,39:1); depois: **10/10 passed** | PASS após correção | terminal |
| 3 | Medição inicial | `#7f8ea3` sobre `#1e293b` = 4,39 | FAIL (AA 4.5) | tabela do teste |
| 4 | Token `#8492a6` | 4,63 sobre elevated; 5,61 sobre panel; 6,07 sobre canvas | PASS | tabela do teste |
| 5 | `svelte-check` | 0 erros, 0 warnings | PASS | terminal |
| 6 | Vitest completo | 110/110 | PASS | terminal |
| 7 | Playwright completo | 52 passed, 1 failed (`overlay_setup` sob carga); isolado: 3/3 | flake conhecido | terminal |
| 8 | Gate completo do PR | pendente | pendente | `gh pr checks` |

## Medições relevantes (WCAG 2.2 AA)

- Texto: `text`, `text-secondary` e `text-muted` sobre canvas/panel/elevated/inner, ambos os temas → ≥ 4,5:1 após a correção.
- Marca/acento: ≥ 4,5:1 como texto no canvas; ≥ 3:1 como indicador no panel.
- Tinta sobre botão preenchido: ≥ 4,5:1.
- Foco: ≥ 3:1 como indicador não textual.
- Badges de estado: texto (70% tone + 30% text) sobre fundo (12% tone sobre panel) ≥ 4,5:1; tone como indicador ≥ 3:1.

## ACR (independente, contexto limpo)

- Rodada 1: `correct-with-findings`, sem blocker/high.
- Médio corrigido: a matriz de badges exercitava `--ds-state-*`, que nenhum componente consome;
  agora usa os `--ds-color-*` que as regras `[data-tone]` realmente aplicam, e o fundo tintado é
  composto sobre cada superfície (canvas/panel/elevated/inner), não só o panel.
- Low corrigido: `asRgb` rejeita alfa ≠ 1 em vez de descartá-lo silenciosamente.
- Low corrigido: o resolvedor de `var()` sobre mapa parcial foi removido; tokens auditados são
  cores concretas e um alias falha alto em vez de resolver contra um mapa incompleto.
- Info corrigido: comentários do utilitário alinhados ao uso real.
