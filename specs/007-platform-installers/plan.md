# Plan — 007: rpm oldest-base + gate por formato no release

## Desenho

1. **Bundle**: `tauri.conf.json` `targets: ["deb", "rpm"]`; o binário e os `resources/overlay-payload/*` já staged são os mesmos para os dois formatos.
2. **Piso do plugin**: `scripts/ci/dolphin_build.sh` troca o default `fedora:45` → `fedora:44` (header do script atualizado). Efeito colateral desejado e declarado: o `.so` do `.deb` passa a ser o da F44 (hash muda; forward-compat para F45 é `[INF]` a validar no probe). A matriz do ciclo 149 continua disponível via `FEDORA_IMAGE`/`QT_KF_MATRIX_IMAGES` explícitos.
3. **Gate por formato** (`release.yml`): o step `check` emite `needed_deb` e `needed_rpm` independentes (substring `.deb` / `.rpm` na lista de assets, mesma mecânica atual); todos os steps de build/create rodam sob o output agregado `needed` (= qualquer formato faltante; `needed_deb`/`needed_rpm` sozinhos gated os uploads); uploads separados por formato, cada um com seu `--clobber` só no arquivo do formato. Build-before-create e a nota de recuperação por rerun no mesmo SHA ficam intactos.
4. **Prerequisito rpm**: o step de apt prerequisites ganha o pacote `rpm` (fornece `rpmbuild` no Ubuntu) — sem ele o bundler falha explicitamente, nunca publica parcial silencioso.
5. **Provas**: simulação local do gate (4 estados de presença sobre o snippet real); `dolphin_build.sh` com o novo default (build F44 verde + hashes); install probe do `.rpm` gerado somente se houver `rpmbuild` disponível localmente — sem ele, a prova de geração fica para o run de release pós-merge do SWE e é registrada `[NV]` até lá (nunca afirmada).

## Rollback

- Reverter o workflow/config volta ao comportamento mono-`.deb` anterior (o artefato da release já publicada não é tocado).
- Se o rpm gerar dependências erradas em produção, o gate por formato permite reconstruir só o `.rpm` via rerun no mesmo SHA.

## Fora de escopo

- Qualquer formato além de deb/rpm (AppImage `DEFER` na matriz — decisão somente se o specify de follow-up medir tamanho/piso; exe/dmg/apk condicionados às pré-condições do assess).
- Assinatura/notarização de qualquer formato; Flatpak; alteração de `verify.sh`/`ci.yml` além do efeito do novo default de imagem (o CI-heavy consome `dolphin_build.sh` e passa a buildar F44 — comportamento esperado e coberto pelo gate).
- Pin de imagem do runner Ubuntu (`ubuntu-latest` rolling) — resíduo declarado, não desta fatia.
