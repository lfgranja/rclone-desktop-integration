# Idea Intake: Android write path no provider SAF

- **Slug**: android-write
- **Created**: 2026-12-19
- **Source**: decisão D4 do SWE (entrevista de 2026-12-19) + repo `apps/android/`
- **Type**: new-capability
- **Desvios**: rota curta declarada — pesquisa de 1 eixo e síntese feitas pelo orquestrador (sem spawn de subagente), define compacto, shape com 2 opções + do-nothing, decide integral. Profundidade reduzida porque o escopo já foi fixado pelo SWE (D4); o desvio é dado auditável, não omissão silenciosa.

## Idea (as captured)

> D4: "Escrever a spec de escrita" — opção escolhida: "Abre spec própria para escrita no provider (muda o contrato read-only por desenho e exige validação no device)."

## Restated

Add write operations to the Android SAF provider so files under the rclone remotes can be created, edited, renamed and deleted from DocumentsUI or any SAF client, reusing the in-process engine and keeping credentials and operational state out of the provider.

## Origin & Context

- **Raised by**: SWE, 2026-12-19 (decision interview, D4).
- **Trigger**: the provider is read-only by design (only `onCreate/queryRoots/queryDocument/queryChildDocuments/openDocument` are overridden in `RcloneDocumentsProvider.kt`); `OBJETIVO.md` P4 names "cache abrível, estado de upload" as the goal, and the README lists Android as a project goal.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: which SAF methods enter v1: `createDocument`, `deleteDocument`, `renameDocument`, `openDocument` with `"w"`, `isChildDocument`, `copyDocument`/`moveDocument`?]
- [NEEDS CLARIFICATION: which write methods the pinned gomobile AAR actually registers (`operations/uploadfile`, `operations/copyfile`, `operations/mkdir`, `operations/deletefile`, `operations/movefile`)?]
- [NEEDS CLARIFICATION: streaming write through the engine vs staged (temp file → upload) and its fail-closed semantics?]
- [NEEDS CLARIFICATION: overwrite/conflict policy for `openDocument "w"` on an existing file?]
- [NEEDS CLARIFICATION: what the `mdmv_state`/`mdmv_percentage` columns show during an upload, honestly?]
- [NEEDS CLARIFICATION: device venue for the instrumented tests (2201117TY was connected on 2026-12-18; current presence `[NV]`)?]
