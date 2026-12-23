# Evidence — matriz Dolphin/Qt além do par Fedora 44/45

- **Data**: 2026-12-23
- **Venue**: host local (Fedora 45); builds em containers Docker `fedora:43`,
  `fedora:44` e `fedora:46`; carga GUI no container `fedora:46` (Qt 6.12.1,
  KF6 6.33.0) com Dolphin sob Xvfb.
- **Objetivo**: estender a evidência de compatibilidade do plugin Dolphin
  (overlay + action) além do par documentado Fedora 44/45.

## Build por base `[EV]`

Comando (o script não stageia nada; artefatos em `SMOKE_OUT`):

```bash
SMOKE_OUT=/tmp/opencode/dolphin-matrix/f<N> FEDORA_IMAGE=fedora:<N> \
  bash scripts/ci/dolphin_build.sh
```

| Base | Build | Qt mínimo exigido no load | `rcloneoverlay.so` sha256 |
|---|---|---|---|
| fedora:43 | PASS | **Qt_6.10** | `8cc4506692585adde8201e9a50b330068bf197adc23af724f32fcdeebca44470` |
| fedora:44 | PASS | **Qt_6.11** | `ecba2853fc3bcd58d7f6c794b144653143167fa40e21b2a3c3f416215e9f49ae` |
| fedora:46 | PASS | **Qt_6.12** | `4c82d5e55074bee696eec516a70fcc0d1c07c69527e2d2074b8d3f864eb3e36b` |

Hashes reconferidos por `sha256sum` nesta sessão; os símbolos por
`objdump -T <so> | grep -oE 'Qt_6\.[0-9]+' | sort -u`. O `rcloneaction.so` de
cada base também foi construído e hashado no relatório da pesquisa.

## Carga GUI no fedora:46 `[EV]`

Dolphin real sob Xvfb no container, com a projeção de overlay:

- Projeção fresca: emblemas pintados; reescrita idêntica (controle) **não muda
  nada** — `compare -metric AE -fuzz 2%`: **0**;
- Projeção expirada limpa os emblemas — `compare`: **487.661** (> 50).

As três capturas de tela estão em `gui46/` (`fresh.png`, `control.png`,
`expired.png`) e as métricas foram reconferidas nesta sessão com o
ImageMagick do host, não apenas lidas do log do subagente.

## Leitura

- KF6 não carrega versões de símbolo: a exigência é por soname, e o
  `DT_NEEDED` é idêntico nas três bases.
- O artefato de release (base `fedora:44`) carrega em **Qt ≥ 6.11**
  (Fedora 44..46+); só o artefato da base 43 cobre Qt 6.10; o da base 46 exige
  Qt ≥ 6.12. Isso confirma a escolha da base mais antiga como origem do
  artefato empacotado.

## Limites

- Temas e outros desktop environments do Dolphin seguem `[NV]`; a
  visualização em lista não foi re-testada aqui (já provada na base padrão).
- GUI provada só no fedora:46 (Qt 6.12); fedora:43/44 tiveram build e
  símbolos, não GUI.
- Um host, containers descartáveis; Dolphin 26.12.
