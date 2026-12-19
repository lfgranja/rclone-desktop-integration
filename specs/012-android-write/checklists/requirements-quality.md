# Requirements Quality Checklist: Android write path

- **Spec**: `specs/012-android-write/spec.md`
- **Data**: 2026-12-19

## Completude

- [x] Cada requisito funcional (FR-001…FR-012) é verificável por teste ou inspeção.
- [x] Cada história tem Independent Test e Acceptance Scenarios.
- [x] Edge cases enumerados (falha, FD vazio, path forjado, remote sem suporte, diretório, rename, cancelamento, concorrência).
- [x] Non-goals explícitos (sync, conflitos, background, UI de status, outras plataformas).
- [x] Entidades-chave descritas sem implementação.

## Clareza

- [x] Vocabulário SAF/RC usado no sentido das autoridades (Android `DocumentsProvider`, rclone RC).
- [ ] `[NEEDS CLARIFICATION]` política de overwrite para `openDocument "w"` (FR-006) — resolver no `clarify`.
- [ ] `[NEEDS CLARIFICATION]` semântica de `deleteDocument` em diretório (FR-002 fixa "vazio ou recusa"; confirmar no `clarify`).

## Consistência

- [x] FR-008 reconcilia com a decisão C3: upload state vem da escrita em voo, não do status VFS por arquivo.
- [x] Nenhum requisito exige root, mount nativo ou permissão nova.
- [x] Nenhum requisito duplica estado operacional no provider.

## Mensurabilidade

- [x] SC-001…SC-006 têm prova planejada (roteiro, teste determinístico, varredura, ids forjados, propriedade, device).
- [x] Nenhum SC depende de número não medido.

## Evidência

- [x] A superfície de escrita do AAR está marcada `[NV]` e é condição do `go`, nunca presumida.
- [x] O device está `[NV]` na leitura de 2026-12-19 e precisa estar presente na implementação.
