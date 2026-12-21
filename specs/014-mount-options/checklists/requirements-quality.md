# Requirements Quality Checklist: 014 mount-options

**Purpose**: qualidade dos requisitos do spec (não a implementação).
**Created**: 2026-12-20 · **Spec**: `specs/014-mount-options/spec.md`

## Completude e clareza

- [x] Cada história tem prioridade, teste independente e cenários aceitos.
- [x] FRs cobrem schema, tipagem, validação, canal correto (FieldName), guarda-corpos, proibições e degradação.
- [x] Não-objetivos explícitos: persistência de perfil, passthrough, daemon, debug_fuse, read-back.
- [x] Casos-limite enumerados (sensitive, advanced, tipo desconhecido, falha de mount, daemon reiniciado).
- [x] Nenhum `[NEEDS CLARIFICATION]`: as questões abertas do assessment viraram premissas declaradas.

## Mensurabilidade e testabilidade

- [x] SC-001 exige o efeito observável no daemon (`CacheMode=2`), não só o clique.
- [x] SC-002 fixa a contagem de chamadas com valor inválido.
- [x] SC-003/SC-004/SC-005 são checáveis por teste de mapeamento/schema.

## Consistência

- [x] Condições do `go` condicional incorporadas: schema do fork (premissa, fechada por #730), validação no cliente (FR-003), canal FieldName (FR-004), guarda-corpos (FR-005), proibições (FR-006).
- [x] Terminologia estável: "schema", "FieldName", "bloco aninhado", "guardas".
