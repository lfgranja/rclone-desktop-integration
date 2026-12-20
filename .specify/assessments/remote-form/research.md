# Idea Research: formulário dinâmico de remoto

- **Slug**: remote-form
- **Created**: 2026-12-20
- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para gerar o formulário a partir de `config/providers`?
- **Evidence confidence (overall)**: high
- **Fontes**: `sources/remote-form.md`.

## Users & Demand

Dor #10 (auth/token crípticos) e concorrente #17 (setup de conta). Hoje o usuário digita `chave=valor` em texto livre, sem tipos, defaults ou ajuda.

## Prior Art

O rclone anuncia o schema completo por `config/providers` (71 providers, 1007 options numa versão), com `Type`, `Default`, `Examples`, `Advanced`, `Sensitive`, `IsPassword`; `config/create|update|get|unset` existem no RC.

## Market & Context

Pulado (produto interno).

## Data & Constraints

- Editar valores existentes é inseguro: `config/get` devolve senha obscurada (reversível) e token em claro `[EV]`.
- O wizard OAuth só responde 3 perguntas fixas; generalizar é trabalho próprio `[EV]`.
- `config/create` grava seção incompleta e retorna `{}` (falso sucesso) `[EV]`.
- Escala do schema exige colapso de avançados `[EV]`.
- Fork `[NV]`.

## Evidence Against the Idea

Substituir o editor bruto removeria o fallback de provedores desconhecidos e do token manual; pré-preencher segredos vazaria credencial; o formulário OAuth completo é uma fatia bem maior.

## Síntese

`go` para **C (formulário só no criar, editar continua bruto com "em branco = manter")** e o schema de `config/providers` com colapso de avançados, mascarando `Sensitive`/`IsPassword`; `defer` para o stepper E completo e o wizard OAuth generalizado (D) em fatia própria; `kill` para substituir o editor bruto e pré-preencher segredos.

## Gaps & Open Questions

- `[NV]` `config/providers` no fork.
- `[NEEDS CLARIFICATION: o cache do schema é por sessão apenas?]`

## URL Trust Policy

Fontes públicas `https` (rclone.org, github.com) + sondas locais → allowlist por classe; nenhuma recusada.

## Fontes

Ver `sources/remote-form.md` §7.
