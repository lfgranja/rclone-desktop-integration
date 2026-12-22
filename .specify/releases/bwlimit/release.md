# Release: bwlimit (spec 022)

**Data**: 2026-12-22 · **Trem de release**: `v0.0.x-alpha` (o bump é decisão do SWE).

## SemVer

- Nova capacidade (limite de banda em runtime pelo painel) sem quebra de contrato → **minor** no trem: `v0.0.24-alpha` (ou o número que o SWE decidir).

## Changelog

- Controle de limite de banda no painel de transferências: exibe o limite atual e aplica um novo (`1M`, `1M:2M`, `off`) ao daemon.
- Validação local do rate (binário, `UP:DOWN`, `off`) com o retorno canônico do daemon exibido.
- Rótulo explícito de escopo global do daemon, separado da cota por remote; aviso de que vale até reiniciar.
- Runtime-only: nada é persistido. Consulta ao abrir o painel, sem polling.

Fecha: FR-001..FR-009 do `specs/022-bwlimit/spec.md`.

## Rollback

Reverter os commits da branch; o daemon volta ao limite anterior no próximo reinício.

## Comunicação

- PR didático com mídia e evidência.
- Notas do trem de release quando o SWE publicar.
