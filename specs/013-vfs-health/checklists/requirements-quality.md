# Requirements Quality Checklist: 013 vfs-health

**Purpose**: qualidade dos requisitos do spec (não a implementação).
**Created**: 2026-12-20 · **Spec**: `specs/013-vfs-health/spec.md`

## Completude e clareza

- [x] Cada história tem prioridade, teste independente e cenários aceitos.
- [x] Os FRs cobrem leitura, honestidade (off/ambíguo/indisponível/estimativa), degradação isolada e read-only.
- [x] Não-objetivos explícitos: ações sobre o cache, tempo real, atribuição ambígua, não-Linux.
- [x] Casos-limite enumerados (payload inválido, disco ausente, metadata O(n), daemon reiniciado, muitos mounts).
- [x] Nenhum `[NEEDS CLARIFICATION]` aberto: as questões abertas do assessment (onde exibir; polling) viraram premissas declaradas, decididas no plano.

## Mensurabilidade e testabilidade

- [x] SCs são observáveis e ligados a um roteiro (SC-001 exige execução com evidência no head exato).
- [x] Honestidade é testável por payload: SC-003 (ambíguo), SC-004 (inválido), SC-005 (estimativa/outOfSpace).
- [x] SC-002 fixa a contagem de chamadas (`core/du` zero com cache off), não só o texto exibido.

## Consistência

- [x] FRs e SCs não se contradizem: read-only (FR-007) com dados sempre do rclone (FR-008).
- [x] Terminologia estável: "cache em disco", "ambíguo", "indisponível", "estimativa do cleaner".
- [x] As condições do `go` condicional do assessment estão incorporadas como FRs/SCs (FR-003, FR-004, FR-005, FR-006).

## Riscos de requisito

- [x] Nenhum requisito inventa número quando o RC não responde (FR-005, FR-009).
- [x] Nenhum requisito depende de estado persistido no app (FR-008).
