# Release — overlay-python-delivery (payload embutido)

- **Slug**: `overlay-python-delivery`
- **Versão proposta**: `0.0.2-alpha` (PATCH/MINOR de alpha; o payload embutido não quebra contrato de status)
- **Data**: 2026-12-10
- **Status**: **planned** — nenhum release, tag, deploy ou publicação foi executado

## Pré-release

| Item | Situação |
|---|---|
| R1 — assessment | `[EV]` `Verdict: go` em `.specify/assessments/overlay-python-delivery/decision.md` |
| R3 — clarify | `[EV]` precedência decidida: env > embutido > XDG; override inválido falha |
| R4 — validação | **pendente**; `validate.md` não aprovado (R4 não emitido) |
| R6 — tasks-toissues | `[EV]` issues #376–#382 com a chave `003-overlay-python-delivery-T###` |
| Gate | `[EV]` local `verify.sh` `EXIT=0` em `c47f4f8` (54 e2e, secrets 734/0) + crate Tauri; CI remoto a observar no PR |

## Mudanças propostas

- Payload Python compilado no binário (`include_bytes!`) e instalado da memória; override de dev preservado; XDG legado inalcançável por desenho.
- Instalador por bytes compartilhando atomicidade/rollback com o instalador por caminho.
- README da família Python e evidência de validação.

## Rollback

Reverter o merge; o comando volta a exigir payload externo e os arquivos instalados são removidos pelo uninstall existente. Sem migração, schema ou estado persistido.

## R7

Não emitido. A release depende de R4 aprovado, gate verde no head exato, SemVer/changelog ligando FR/T/bug, rollback e comunicação — e de decisão humana.
