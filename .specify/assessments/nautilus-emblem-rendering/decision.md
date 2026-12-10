# Decision: Emblemas desenháveis no Nautilus via PNGs sized por usuário

- **Slug**: `nautilus-emblem-rendering`
- **Decided**: 2026-12-10
- **Verdict: go** — para uma implementação seguinte (SDD próprio) que instala PNGs rasterizados dos seis emblemas nos diretórios sized do `hicolor` por usuário e remove o guard do ciclo 091, fazendo o Nautilus desenhar como Nemo/Caja já fazem.
- **Artifacts reviewed**: research.md (este diretório) | evidência visual `.specify/validations/nautilus-emblem-assess/evidence.md`

## Resposta direta

O Nautilus nunca esteve incapaz: ele exige que o `GtkIconTheme` resolva o nome do emblema **no tamanho de exibição**. Ícones só em `scalable/apps` (SVG, sem registro de tamanhos no tema do usuário) passam no `has_icon` mas falham no lookup desenhável — daí o glifo de imagem ausente (090) e o guard defensivo (091). Com PNGs 16/22/32/48 em `hicolor/<size>/emblems` do próprio usuário, os três emblemas foram **desenhados e vistos** no Nautilus 46 em sandbox (54/62/50 px), sem tocar o diretório do sistema.

## Matriz de disposições

| Item | Disposition | Justificativa (1 linha) |
|---|---|---|
| 1. Embarcar PNGs pré-rasterizados (16/22/32/48) e instalá-los em `hicolor/<size>/emblems` por usuário | ADOPT | Provado no experimento C2; per-user, sem root, sem rede. |
| 2. Rasterizar em runtime no instalador Rust | REJECT | Sem dependência de imagem hoje; PNGs pré-gerados versionados são determinísticos e testáveis. |
| 3. Manter guard 091 (Nautilus provider-only) | REJECT (superado) | Era a mitigação correta para o estado anterior; com os PNGs o desenho acontece. |
| 4. Instalar também em `~/.icons` legado e/ou sistema | REJECT | C2 sozinho bastou; sistema exigiria root (fora de escopo). |
| 5. Manter os SVGs atuais (`scalable/apps`) | ADOPT | Nemo/Caja/Dolphin os consomem; convivem com os PNGs. |
| 6. Bissecionar subconjunto mínimo de tamanhos antes de implementar | DEFER | C2 completo é a evidência; otimizar ⊆ tamanhos é refinamento pós-implementação. |

## Condições para a implementação (ciclo seguinte)

1. PNGs gerados dos SVGs atuais (mesma arte), embutidos no binário ao lado dos SVGs; instalador escreve `hicolor/<size>/emblems/rclone-*.png` nos 4 tamanhos, com a mesma atomicidade/rollback dos demais arquivos.
2. Remover o guard `manager_namespace == "Nautilus"` e restaurar a expectativa dos testes (Nautilus pinta).
3. Atualizar `scripts/ci/nautilus_overlay_validate.sh` de tripwire negativo para assertiva positiva (emblemas presentes), com inspeção visual no evidence.
4. Painel/README voltam a prometer emblema visível também no Nautilus, com a ressalva de temas não-Adwaita `[NV]` até validação.
