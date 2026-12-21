# Release: safe-unmount (spec 015)

**Data**: 2026-12-21 · **Trem de release**: `v0.0.x-alpha` (o bump é decisão do SWE).

## SemVer

- Nova capacidade (aviso e dreno antes de desmontar) sem quebra de contrato → **minor** no trem: `v0.0.17-alpha` (ou o número que o SWE decidir).

## Changelog

- Antes de desmontar um remote, o app lê a fila de uploads do VFS (`vfs/queue`) e avisa com itens/bytes reais quando há pendências.
- "Aguardar" acelera a expiração dos itens (`vfs/queue-set-expiry` por id) e acompanha por polling com timeout de 30 s renovável; "Desmontar mesmo assim" e "Cancelar" sempre existem.
- Fila não observável (cache `off`, daemon antigo ou erro) não gera aviso nem falso "tudo salvo": o comportamento nativo é preservado.

Fecha: FR-001..FR-006, FR-008..FR-010 do `specs/015-safe-unmount/spec.md` (FR-007, gate da parada do daemon, adiado no `converge.md`).

## Rollback

Reverter os commits da branch; nada é persistido (sem perfil salvo, nenhuma configuração é escrita).

## Comunicação

- PR didático com mídia e evidência.
- Notas do trem de release quando o SWE publicar.
