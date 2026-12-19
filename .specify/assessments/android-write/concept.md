# Concept: Android write path no provider SAF

- **Slug**: android-write
- **Created**: 2026-12-19
- **Recommended option**: Option A

## Options

### Option A — SAF write sobre operações RC, conteúdo por staging

- Metadados diretos pelo engine: `createDocument` (diretório → `operations/mkdir`; arquivo → criação vazia), `deleteDocument` → `operations/deletefile`, `renameDocument` → `operations/movefile`, `isChildDocument` derivado da listagem.
- `openDocument` com `"w"`: o provider entrega um pipe SAF; o conteúdo é gravado num arquivo de staging privado do app e, no fechamento, enviado pelo engine (`operations/uploadfile` multipart ou `copyfile` de um staging remote). O destino só é tocado quando o upload conclui.
- Prós: compatível com a superfície RC genérica já existente; determinístico e testável; fail-closed por construção (destino intacto até o sucesso); reusa a validação de ids.
- Contras: espaço temporário; escrita dupla; latência no fechamento.

### Option B — Escrita em streaming pelo engine

- O FD SAF é ligado diretamente a um método RC de upload em streaming, se o AAR pinado expuser um.
- Prós: sem espaço temporário; menor latência.
- Contras: `[NV]` se o engine expõe upload em streaming; escrita parcial em falha; mais difícil de testar.

### Option C — Do nothing (manter read-only)

- Prós: risco zero. Contras: não satisfaz o objetivo; P4 fica pela metade. É shape válido, mas não sustenta o `go`.

## Recommendation

**Option A** para a v1. É a única compatível com o que está provado (chamada RC genérica), preserva o fail-closed e pode ser provada deterministicamente. A Option B só entra se a fase de implementação provar um método de streaming no AAR.

## Out of Scope (for the recommended option)

- Upload em background após o fechamento do FD, sync, conflitos, UI de status por arquivo.

## Assumptions to Validate

- O AAR pinado registra as operações de escrita necessárias (`operations/uploadfile` ou equivalente) `[NV]`.
- Os callbacks SAF de escrita podem ser servidos em thread de trabalho com pipe FD.
- O device 2201117TY segue disponível para os testes instrumentados.
