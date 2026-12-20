# Idea Intake: saúde do cache VFS e disco por mount

- **Slug**: vfs-health
- **Created**: 2026-12-20
- **Source**: pedido do SWE (2026-12-20) + `.specify/assessments/feature-scan-20261220/research.md` (candidato #1)
- **Type**: improvement

## Idea (as captured)

> "Saúde do cache VFS + disco por mount (vfs/stats, core/du) — dor alta, esforço baixo."

## Restated

Mostrar, por mount, o que o engine já sabe sobre o cache VFS (uso, arquivos com erro, uploads pendentes, opções efetivas) e o espaço em disco, para o usuário agir antes de o mount travar ou encher o disco.

## Origin & Context

- **Raised by**: SWE, 2026-12-20, a partir da varredura de funcionalidades.
- **Trigger**: dores #1 (cache enche o disco) e #3 (mount preso com uploads pendentes) de `sources/user-pain-points.md`; nenhum concorrente resolve.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: o fork pinado expõe `vfs/stats` e `core/du`? (testar ao vivo)]
- [NEEDS CLARIFICATION: com `--vfs-cache-mode=off` (default atual), o que `vfs/stats` retorna? há algo útil a mostrar?]
- [NEEDS CLARIFICATION: como associar um mount a um VFS para exibir por mount?]
- [NEEDS CLARIFICATION: que números exibir sem inventar estado (uso do cache, erros, pendências, disco livre)?]
