# Evidence — emblemas PNG no Nautilus (ciclo 094)

- **Date**: 2026-12-11
- **Branch/worktree**: `feature/094-nautilus-emblem-pngs` / `.specify/queue/worktrees/nautilus-emblem-implementation`
- **Base**: `dev @ d9bb3a9`
- **Head de implementação**: `0cd3b58` (gate completo nesse commit; este pin é delta documental)
- **Geração dos PNGs**: `rsvg-convert` 2.58.0 (container `ubuntu:24.04` + `librsvg2-bin`): para cada tamanho N em {16,22,32,48}, `rsvg-convert -w N -h N <svg> -o png/<N>x<N>/<stem>.png` — 24 arquivos, 30.667 B no total (96 KB em blocos de disco)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --lib overlay` | 30 passed (install 57, retenção nas duas ordens, rollback, rejeições PNG) | PASS |
| 2 | crate Tauri `cargo test --locked` | `test=0`; embutido instala 57 sem payload dir; override sem PNG rejeitado; magic PNG assertido | PASS |
| 3 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py'` | `Ran 20 tests OK` (Nautilus volta a pintar; guard removido) | PASS |
| 4 | `bash scripts/ci/nautilus_overlay_validate.sh` (payload novo) | PASS 2026-12-11T01:36:19Z (54/62/50 px); captura inspecionada visualmente — três emblemas desenhados | PASS |
| 5 | `nemo_overlay_validate.sh` + `caja_overlay_validate.sh` | NEMO PASS (284/337/282, lifecycle intacto); CAJA PASS 01:41:34Z (155/177/154) | PASS |
| 6 | crate (`fmt=0 clippy=0 test=0`) + `bash verify.sh` no head `0cd3b58` | `verify: PASS EXIT=0` (54 e2e; secrets 754/0) | PASS |

- **[NV]**: deb real via UI com o payload novo (o teste embutido do crate cobre as mesmas constantes/caminho); temas não-Adwaita; list view do Nautilus.
