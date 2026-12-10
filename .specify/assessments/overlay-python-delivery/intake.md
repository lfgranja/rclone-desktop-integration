# Idea Intake: Entrega do payload Python (embarcar vs baixar na primeira execução)

- **Slug**: overlay-python-delivery
- **Created**: 2026-12-10
- **Source**: operador (sessão 2026-12-10) + código local (`apps/desktop/src-tauri/src/commands/overlay.rs`, `tauri.conf.json`, `.github/workflows/release.yml`) + decisões anteriores (`overlay-setup-ux` #5/#6, `overlay-integrations` 2a)
- **Type**: delta/refinamento da story de ativação (overlay-setup-ux) para o payload da família Python entregue no ciclo 084
- **Desvios**: rota curta declarada (§6 do prompt do ciclo): 1 eixo sequencial sem fan-out, define compacto, shape mínimo (≥2 opções), decide integral. Justificativa: a decisão-mãe já existe (overlay-setup-ux #5 ADOPT embarcar, #6 DEFER baixar); esta rodada decide **como** embarcar o payload Python, não reabre o funil inteiro.

## Idea (as captured)

> Realmente precisamos empacotar python?
> Não podemos deixar o python para o download junto com a extensão que o demanda, na primeira execução?

## Restated (neutro, sem solução)

Decidir **como** o payload da extensão Python (`rclone_overlay.py` + 6 ícones, ~13 KB) chega ao disco do usuário quando ele ativa a integração Nautilus/Nemo/Caja: (a) embarcado no aplicativo (binário ou bundle), (b) baixado na primeira execução sob demanda, ou (c) outra forma de distribuição. O "python" da pergunta é o **script da extensão**, não o runtime Python (esse é dependência do host: `nautilus-python`/`nemo-python`).

## Origin & Context

- `[EV]` PR #360 entregou a extensão e o instalador por usuário; o instalador exige um **payload completo** (script + 6 ícones) em `RCLONE_OVERLAY_PAYLOAD_DIR` ou em `<XDG data dir>/rclone-desktop-integration/overlay-payload`; sem ele, os comandos falham com a string fixa `overlay payload is not available` (com override incompleto, a falha posterior é `unable to install python overlay integration`).
- `[EV]` `apps/desktop/src-tauri/tauri.conf.json` empacota apenas `deb` e **não** declara `bundle.resources`; `.github/workflows/release.yml` apenas cria o GitHub Release (não anexa artefatos); o deb é gerado no gate pesado e enviado como artifact do run, não como release asset.
- `[EV]` O README do nautilus-python (mirror GNOME) documenta que extensões são carregadas de `$XDG_DATA_HOME/nautilus-python/extensions` (e `$XDG_DATA_DIRS/...`) e que **reiniciar o gerenciador** é necessário.
- `[EV]` Decisão anterior `overlay-setup-ux` (2026-12-07): #5 **ADOPT** embarcar os plugins (offline, sem supply-chain), #6 **DEFER** baixar na hora (só com manifesto assinado + chave fixada + necessidade medida), transversal **REJECT** download de binário sem assinatura com chave fixada.
- `[EXT]` Tauri v2 documenta `bundle.resources` e `BaseDirectory::Resource` para embarcar arquivos no bundle (docs atualizadas em 2026-11-25).

## First-Glance Unknowns

- `[NV]` O deb atual inclui o payload? (não: sem `resources`, e nenhum passo copia o payload para o bundle) — a confirmar no artefato do run.
- `[NV]` Custo/atrito de embutir via `include_bytes!` vs `bundle.resources` (tamanho, caminho em dev/deb, testes).
- `[NV]` Se a opção de download atenderia às condições já registradas (manifesto assinado, chave fixada, razão medida) sem nova infraestrutura.
- `[NV]` Comportamento do AppImage (não construído hoje) — fora deste delta.

## Need clarification?

Nenhuma bloqueante. NC-1: "qual o canal real de distribuição hoje?" é respondida no research (release sem artefatos; deb só como artifact de CI).
