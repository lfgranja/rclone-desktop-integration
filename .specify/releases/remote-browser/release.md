# Release: remote-browser (spec 020)

**Data**: 2026-12-21 · **Trem de release**: `v0.0.x-alpha` (o bump é decisão do SWE).

## SemVer

- Nova capacidade (navegar e operar um remote pela GUI) sem quebra de contrato → **minor** no trem: `v0.0.22-alpha` (ou o número que o SWE decidir).

## Changelog

- Navegador do conteúdo de um remote no painel de remotes: listar, abrir diretório, subir.
- Operações: criar pasta, copiar (job assíncrono acompanhado pelo painel de transferências), mover e apagar com confirmação em dois passos.
- Ações desabilitadas quando o backend não anuncia a feature; caminho validado antes de qualquer chamada.

Fecha: FR-001, FR-003..FR-006 e FR-008..FR-010 do `specs/020-remote-browser/spec.md`; FR-002 e FR-007 ficam parciais (registrado no `converge.md`).

## Rollback

Reverter os commits da branch; nada é persistido pela UI.

## Comunicação

- PR didático com mídia e evidência.
- Notas do trem de release quando o SWE publicar.
