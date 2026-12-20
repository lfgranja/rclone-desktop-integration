# Concept: operações de remote como jobs RC

- **Slug**: remote-operations
- **Created**: 2026-12-20
- **Recommended option**: B

## Options

### Option A — Kill/observar apenas
Nenhuma execução; só leitura de status.
- Prós: seguro. Contras: não resolve a dor e desperdiça a evidência.

### Option B — Navegador read-only (recomendada para começar)
`operations/list|stat` (+ cota existente) num navegador de remote; zero mutação.
- Prós: menor risco, entregável isolado, prova o encanamento (resolução fs/remote, parse, caminhos). Contras: não muta.

### Option C — B + CRUD de item único
`mkdir`, `copyfile` para destino novo, `movefile` com confirmação de sobrescrita, `deletefile`/`rmdir` com gate advisory de `fsinfo` e confirmação digitada. Sem recursão.
- Prós: valor real com confirmação dupla. Contras: UI de confirmação nova.

### Option D — C + copy/sync como job
`sync/copy` no painel com 1 confirmação; `sync/sync` com dry-run obrigatório + confirmação digitada + `max_delete`; `purge`/`delete` recursivo com preview e dupla confirmação.
- Prós: delega ao rclone. Contras: risco destrutivo; exige sonda e UI cuidadosa.

### Option E — Paridade completa
D + `sync/move`, `rmdirs`, `cleanup`, lote, relatórios ricos. Deferida.

## Recommendation

**B agora**, **C em seguida**, **D condicional** à sonda; **E** e `sync/sync` automático deferidos; **A** só como fallback se a sonda falhar.

## Out of Scope (for the recommended option)

Mutações (na fatia B), `core/command`, `backend/command`, lote, relatórios ricos.

## Assumptions to Validate

- O daemon aceita a raiz como `""` (não `"."`).
- A listagem de um diretório grande é navegável (sem paginação).
- O fork tem `list`/`stat` e `_async`.
