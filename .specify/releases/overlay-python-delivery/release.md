# Release — overlay-python-delivery (payload embutido)

- **Slug**: `overlay-python-delivery`
- **Versão**: `0.0.2-alpha` (pré-release; bump em `tauri.conf.json` + `Cargo.toml`/`Cargo.lock` do crate Tauri)
- **Data**: 2026-12-10
- **Status**: **R7 emitido** (ciclo 090) — a tag `v0.0.2-alpha` e a GitHub Release são criadas pelo workflow `release.yml` no merge de promoção em `main` pelo SWE; o agente não mescla `main` nem publica.

## Pré-release

| Item | Situação |
|---|---|
| R1 — assessment | `[EV]` `Verdict: go` em `.specify/assessments/overlay-python-delivery/decision.md` |
| R3 — clarify | `[EV]` precedência: env válido > embutido > XDG legado (sem branch); override inválido falha |
| R4 — validação | `[EV]` **aprovado com ressalvas** no escopo 003 (`.specify/validations/overlay-python-delivery/validate.md`) |
| R6 — tasks-toissues | `[EV]` issues #376–#382 (`003-overlay-python-delivery-T###`) |
| Gate | `[EV]` local no head de implementação registrado em `evidence.md`; CI remoto no head exato do PR a observar |
| SemVer/changelog | `[EV]` `CHANGELOG.md` `## [0.0.2-alpha] — 2026-12-10` ligando FR-001..FR-008 |
| Labs opt-in | `[EV]` `scripts/ci/{deb_overlay_probe,caja_overlay_validate,nautilus_overlay_validate}.sh` executados em container descartável |

## Mudanças da release

- Payload Python compilado no binário (`include_bytes!`) e instalado da memória; override de dev preservado; XDG legado sem branch por desenho.
- Instalador por bytes compartilhando atomicidade/rollback com o instalador por caminho; ícones também validados em conteúdo.
- Painel com compromisso visual honesto: emblema confirmado no Nemo e no Caja; Nautilus provider-only.
- Scripts de lab containerizados para deb/Caja/Nautilus.

## Rollback

Reverter o merge de promoção em `main` (e o merge em `dev`); o comando volta a exigir payload externo e o uninstall remove os arquivos instalados. Sem migração, schema ou estado persistido. A tag `v0.0.2-alpha`, se criada, deve ser retirada manualmente pelo SWE em caso de rollback pós-release.

## Comunicação

PRs #383 (feature), #384 (promoção 089) e o PR do ciclo 090 com este pacote; escalonamento ao SWE no PR de promoção `dev → main` do ciclo 090.
