# Evidência — reconcile main->dev pós PR #238

## Estado [EV] (2026-12-05)
- PR #238 MERGED (SWE): https://github.com/lfgranja/rclone-desktop-integration/pull/238 (merge commit `e3fead3`)
- Release workflow SUCCESS: https://github.com/lfgranja/rclone-desktop-integration/actions/runs/47536366434
- Release publicada: https://github.com/lfgranja/rclone-desktop-integration/releases/tag/v0.0.1-alpha (prerelease, target `e3fead3`)
- Antes: `main...dev = 1 0` (`main` não ancestral de `dev`).

## Ação
- `git merge --no-edit origin/main` em branch baseada em `origin/dev` => fast-forward para `e3fead3`.

## [NV]
- CI remoto do PR desta reconciliação.
