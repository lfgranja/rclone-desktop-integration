# Concept: unmount seguro com fila de uploads

- **Slug**: safe-unmount
- **Created**: 2026-12-20
- **Recommended option**: B

## Options

### Option A — Bloqueio rígido do unmount
Recusar o unmount enquanto `uploadsInProgress+uploadsQueued > 0`.
- Prós: simples. Contras: falso gate (não vê writers abertos; sem saída se um upload travar; com cache off sempre passa).

### Option B — Aviso + dreno com escape (recomendada)
Diálogo com itens/bytes da fila; "Aguardar" acelera `queue-set-expiry`, faz polling do `vfs/stats` com timeout e cancelar; "Desconectar mesmo assim" segue o nativo. Mesmo gate na parada do daemon.
- Prós: honesto, não trava, cobre o caso comum; usa só API existente.
- Contras: advisory (não impede a corrida final); requer cache > off para ter sentido.

### Option C — Do nothing
- Prós: zero risco. Contras: perda silenciosa segue.

## Recommendation

**B**, condicionada a #3 (opções de mount) para que a fila exista. A isolada é um falso gate; C não satisfaz o goal.

## Out of Scope (for the recommended option)

Dreno atômico garantido, resolução de erros permanentes de upload, plataformas sem cache.

## Assumptions to Validate

- Fork expõe `vfs/queue`/`vfs/stats` (sonda).
- O polling assíncrono não trava a UI.
- O timeout é aceitável pelo usuário.
