# Research: Entrega do payload Python

- **Slug**: overlay-python-delivery
- **Date**: 2026-12-10
- **Evidence confidence (overall): adequate** (fatos locais `[EV]` fortes; um mecanismo da opção recomendada segue `[NV]`)
- **Pergunta decisória**: qual opção de entrega do payload Python (embarcar no app, baixar em runtime, subpacote ou não fazer) é sustentada pela evidência, e sob quais condições?
- **Escala**: rota curta, 1 eixo sequencial (sem subagentes), fontes primárias locais + 2 documentos primários externos.
- **Selos**: `[EV]` verificado no código/fonte acessada · `[EXT]` documento externo primário · `[NV]` não verificado · `[INF]` inferência-síntese do agente.

## Eixo 1 — `entrega-atual-e-opcoes`

| # | Achado | Selo | Fonte |
|---|---|---|---|
| E1 | O instalador exige payload completo (script + 6 ícones) e falha com string fixa quando ausente no caminho normal (override incompleto falha depois, com outra string) | `[EV]` | `commands/overlay.rs` (`resolve_payload_dir_for_python`, `python_payload_is_complete`), testes do crate |
| E2 | O resolver já aceita `RCLONE_OVERLAY_PAYLOAD_DIR` e `<XDG data dir>/rclone-desktop-integration/overlay-payload` (inclui `/usr/share`) | `[EV]` | `commands/overlay.rs` `payload_search_dirs`/`resolve_payload_dir` |
| E3 | O bundle declara só `deb` e **não** declara `bundle.resources` | `[EV]` | `apps/desktop/src-tauri/tauri.conf.json` |
| E4 | O workflow de release só cria o GitHub Release; não anexa deb nem payload | `[EV]` | `.github/workflows/release.yml` |
| E5 | O deb é construído no gate pesado e enviado como artifact do run, não como asset de release | `[EV]` | `.github/workflows/ci.yml` (job do bundle deb) |
| E6 | Extensões nautilus-python carregam de `$XDG_DATA_HOME/nautilus-python/extensions` (ou `$XDG_DATA_DIRS/...`) e exigem reinício do gerenciador | `[EXT]` | README do nautilus-python (mirror GNOME, lido 2026-12-10) |
| E7 | Tauri v2 embarca arquivos via `bundle.resources` e resolve com `BaseDirectory::Resource` | `[EXT]` | https://v2.tauri.app/develop/resources/ (atualizado 2026-11-25) |
| E8 | Decisão-mãe: embarcar plugins **ADOPT**; baixar na hora **DEFER** com manifesto assinado + chave fixada + necessidade medida; download sem assinatura **REJECT** | `[EV]` | `.specify/assessments/overlay-setup-ux/decide.md` (#5, #6, transversais) |
| E9 | Payload medido: script 11.297 B + ícones 1.918 B ≈ 13,2 KB | `[EV]` | `du -b shell_integration/nautilus/...` |
| E10 | A extensão roda dentro do processo do gerenciador (código executado no host do usuário) | `[EV]` | `shell_integration/nautilus/rclone_overlay.py` (InfoProvider) + README nautilus-python |

### Claims register (só as carregáveis)

| id | Afirmação | Selo | Destino |
|---|---|---|---|
| C1 | Código/config não declaram nenhum caminho de entrega do payload; a feature depende de passo manual fora do dev | `[EV]` E1–E5; o conteúdo do deb é `[INF]/[NV]` | problem.md |
| C2 | O payload é pequeno o suficiente para embarcar sem custo relevante | `[EV]` E9 | shape A |
| C3 | Baixar código em runtime exige autenticidade (manifesto assinado + chave fixada + hash antes de carregar) sob a decisão vigente | `[EV]` E8 | shape C (DEFER) |
| C4 | Nautilus carrega a extensão de diretórios do usuário (README); Nemo/Caja usam os mesmos diretórios no nosso código, mas o carregamento deles é `[NV]` separado | `[EXT]` E6 + `[EV]` código | shape A/B |

## Users & Demand

- Usuário Linux que ativa "Nautilus/Nemo/Caja" no painel: hoje recebe erro fixo se o payload não estiver no disco `[EV]`.
- Mantenedor: precisa de um caminho de entrega que não dependa de passo manual nem de rede `[INF a partir de E1–E5]`.
- Empacotador de distro: o resolver já suporta `/usr/share`, mas nenhum subpacote existe `[EV E2/E5]`.

## Prior Art

- nautilus-python: instalação = copiar script para diretório do usuário e reiniciar `[EXT E6]`.
- Tauri: recursos embarcados resolvidos por `BaseDirectory::Resource` `[EXT E7]`.
- Decisão-mãe do produto: offline por padrão, download só com autenticidade `[EV E8]`.

## Market & Context

- O produto é local-first, sem backend e sem conta; um download de código no primeiro uso introduz dependência de rede e de um canal mutável (GitHub Releases) `[EV E8 + INF]`.
- O release atual nem publica artefatos; adicionar download exigiria antes publicar e assinar payloads `[EV E4/E5]`.

## Data & Constraints

- Tamanho do payload ~13 KB `[EV E9]`.
- Bundle atual: deb; AppImage não é construído `[EV E3/E5]`.
- Sem novas chaves persistentes por requisito da decisão-mãe #6 (não por artigo constitucional) e sem root `[EV E8]`.

## Evidence Against the Idea

- **Contra embarcar**: acopla a atualização do payload ao release do app; um bug na extensão exige novo release do binário. Mitigação: o payload é pequeno e versionado junto; hotfix de release é aceitável no estágio alpha `[INF]`.
- **A favor de baixar**: permite atualizar a extensão sem reinstalar o app e reduz o tamanho do pacote em ~13 KB (irrelevante) `[INF]`.
- **Contra baixar**: executa código buscado em runtime no processo do gerenciador; a decisão vigente exige manifesto assinado + chave fixada + hash antes de carregar + necessidade medida — nenhum existe hoje `[EV E8]`; offline/air-gap quebra `[INF]`.

## Gaps & Open Questions

- `[NV]` O deb do CI contém o payload? A configuração não declara `resources` e nenhum passo copia o payload; inferência forte de que não, mas o artefato não foi aberto nesta rodada.
- `[NV]` Comportamento de `include_bytes!` em build cross/CI (caminho relativo estável) — a validar no specify.
- `[NV]` Carregamento em Nemo/Caja é inferido dos mesmos diretórios, não lido em README próprio.
- `[NV]` Empacotamento de fonte (`cargo package`) precisaria incluir `shell_integration/nautilus/` se algum dia for publicado.
- `[NV]` AppImage/snap/Flatpak — fora deste delta.

## Sources

- `[EV]` Código: `apps/desktop/src-tauri/src/commands/overlay.rs`, `apps/desktop/src-tauri/tauri.conf.json`, `.github/workflows/release.yml`, `.github/workflows/ci.yml`, `shell_integration/nautilus/`.
- `[EV]` Decisões: `.specify/assessments/overlay-setup-ux/decide.md`; `.specify/assessments/overlay-integrations/decide.md`.
- `[EXT]` Tauri v2 — Embedding Additional Files: https://v2.tauri.app/develop/resources/ (atualizado 2026-11-25; lido 2026-12-10).
- `[EXT]` nautilus-python README (mirror GNOME): https://github.com/GNOME/nautilus-python (lido 2026-12-10).
