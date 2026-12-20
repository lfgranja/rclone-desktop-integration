# Sources — eixo 3: dores e pedidos reais de usuários

- **Pergunta decisória**: que dores reais de quem usa rclone/GUI de nuvem o rcloneDI poderia resolver?
- **Selos**: datas de publicação preservadas; todo material acessado em 2026-12-20. Maioria EN; buscas PT-BR/DE/ES/FR/JA/ZH/RU retornaram sobretudo docs localizadas, nenhum tema específico de idioma confirmado `[NV]`.
- **Executado por**: subagente de pesquisa (evidência apenas), 2026-12-20.

## 1. Cache VFS enche o disco mesmo com limite configurado · frequência alta
Arquivos abertos não são evictáveis e o limite é checado por intervalo; o mount consome o disco e só volta após limpeza manual (100% de disco apesar de reserva; centenas de GB com limite de 100 MB).
- https://github.com/rclone/rclone/issues/4442 (2020-07-16)
- https://forum.rclone.org/t/rclone-fails-to-control-disk-usage-and-its-filling-the-disk-to-100/41494 (2023-09-04)
- https://forum.rclone.org/t/rclone-uses-hundreds-of-gigabytes-for-cache-while-vfs-cache-max-size-is-0-1g/43926 (2024-01-10)
- https://www.reddit.com/r/rclone/comments/1txa6v2/til_that_rclone_will_create_copies_of_your_files/ (2026-06-05)
**rcloneDI**: painel por mount com uso real do cache e alerta antes de encher o disco.

## 2. Desmontar/desligar com uploads pendentes perde arquivos · alta
O cache de escrita é gravado no unmount, mas os uploads ficam pendentes; desmontar/encerrar antes do write-back faz arquivos "criados com sucesso" desaparecerem.
- https://github.com/rclone/rclone/issues/7309 (2023-09-15)
- https://github.com/rclone/rclone/issues/6490 (2022-10-12)
- https://github.com/rclone/rclone/issues/8767 (2025-08-21)
- https://forum.rclone.org/t/unmount-after-writing-with-vfs-cache-and-multiple-transfer-workers-causes-data-loss/27198 (2021-10-28)
- https://forum.rclone.org/t/vfs-cache-safety-question-is-data-loss-possible/52852 (2025-10-15)
**rcloneDI**: avisar/bloquear o unmount com uploads pendentes, mostrando quantos faltam e oferecendo esperar ou drenar.

## 3. Mount não inicia ou trava com uploads pendentes · alta
Cache de escrita cheio impede o mount de ficar pronto (especialmente sob systemd) e `vfs/stats` não responde; no Windows o ponto de montagem demora quando a pasta de upload não está vazia.
- https://forum.rclone.org/t/rclone-mount-is-not-working-when-uploads-are-pending/33590 (2022-10-18)
- https://forum.rclone.org/t/rclone-mount-in-systemd-is-not-working-when-uploads-are-pending/41695 (2023-09-13)
- https://forum.rclone.org/t/rclone-wont-mount-if-upload-is-pending-will-upload-before-mounting/8325 (2019-01-14)
- https://forum.rclone.org/t/long-delay-in-mount-point-showing-up-on-windows/22672 (2021-03-06)
**rcloneDI**: preflight que detecta "mount preso por cache pendente" e mostra a fila com ação de retomar/drenar.

## 4. Estado do mount "mente" · alta
Pastas somem por um tempo, diretório excluído continua visível, mount sem resposta ainda aparece montado.
- https://forum.rclone.org/t/random-folders-are-not-visible-by-rclone-for-some-time-but-its-actually-there/42358 (2023-10-15)
- https://forum.rclone.org/t/pcloud-mount-deleted-directory-remains-visible/54142 (2026-08-16)
- https://github.com/rclone/rclone/issues/4591 (MacOS cmount: directory content appears empty after a while; data de abertura `[NV]`, acesso 2026-12-20)
- https://forum.rclone.org/t/monti-a-desktop-gui-for-rclone-on-linux-mit/54504 (2026-11-15) — "mounted but unreachable used to look perfectly healthy"
**rcloneDI**: exibir `Unavailable`/`Unmanaged` honestamente e revalidar listagens.

## 5. Perda silenciosa de escrita e corrupção no VFS · média
"Upload succeeded" sem envio, escritas com fsync/close que nunca chegam ao backend, corrupção em write-back, cache compartilhado entre dois rclone.
- https://github.com/rclone/rclone/issues/10013 (2026-09-30)
- https://github.com/rclone/rclone/issues/10186 (2026-10-25)
- https://github.com/rclone/rclone/issues/4293 (2020-05-31)
- https://forum.rclone.org/t/mount-over-sftp-and-vfs-cache-mode-full-causing-data-corruption/19844 (2020-10-18)
**rcloneDI**: nunca mascarar erro: upload falho aparece como falho (id preservado, retry); sinalizar conflito de cache por mount.

## 6. Backlog de cache/uploads não inspecionável nem cancelável · média
Difícil ver o que está preso, quanto falta e como abortar; a comunidade apaga `vfs`/`vfsMeta` na mão; arquivos presos para sempre; estouro de espaço em arquivos grandes.
- https://forum.rclone.org/t/cancel-vfs-cache-sync/32208 (2022-08-02)
- https://forum.rclone.org/t/solved-file-operation-backlog-size-during-mount/41186 (2023-08-23)
- https://github.com/rclone/rclone/issues/7128 (2023-07-10)
- https://forum.rclone.org/t/vfs-cache-safety-question-is-data-loss-possible/52852 (2025-10-15)
**rcloneDI**: tela de transferências com backlog real, pause/stop/retry e inspeção do cache por mount.

## 7. GUI não mostra progresso do mount nem o estado real das transferências · alta
Copiar para o mount parece instantâneo; upload em background sem progresso; pedidos por números iguais aos do `stats`.
- https://forum.rclone.org/t/rclone-gui-r2-bucket-mount-copy-progress/40975 (2023-08-15)
- https://forum.rclone.org/t/rclone-ui-v3-slim-but-mighty/52568 (2025-09-18)
- https://forum.rclone.org/t/web-gui-progress-report/23979 (2021-05-02)
- https://forum.rclone.org/t/error-when-creating-new-mount/51246 (2025-05-19)
**rcloneDI**: progresso de transferência e status do mount no painel.

## 8. Mounts não persistem entre reinícios; systemd vira o "verdadeiro GUI" · alta
- https://forum.rclone.org/t/save-gui-mounted-drives/30558 (2022-05-04)
- https://forum.rclone.org/t/combine-rclone-gui-and-mounts-into-1-service-file-on-ubuntu/49206 (2024-12-24)
- https://forum.rclone.org/t/make-rclone-more-user-friendly-with-a-little-effort/53911 (2026-06-10)
- https://forum.rclone.org/t/monti-a-desktop-gui-for-rclone-on-linux-mit/54504 (2026-11-15)
**rcloneDI**: gerenciar mounts pelo app com persistência e auto-start.

## 9. Ecossistema de GUIs fragmentado e imaturo · alta
- https://www.reddit.com/r/linux/comments/1onc1dz/oc_i_was_frustrated_with_the_lack_of_good_rclone/ (2025-11-03)
- https://www.reddit.com/r/rclone/comments/1htlwzm/have_you_ever_tried_rcloneview/ (2025-01-04)
- https://www.reddit.com/r/DataHoarder/comments/1o3p3kb/software_recommendation_rcloneview_is_an/ (2025-10-11)
- https://www.reddit.com/r/rclone/comments/1mpzith/rclone_gui_manager_i_know_there_is_milions_of/ (2025-08-14)
- https://ultra-explorer.app/compare/best-rclone-gui (Best rclone GUIs in 2026: 7 apps compared; acesso 2026-12-20)
**rcloneDI**: ocupar o buraco Linux com GUI estável e integração real ao gerenciador.

## 10. Erros de autenticação/token crípticos · média
- https://forum.rclone.org/t/unauthorized-requiest-from-gui/18995 (2020-09-09)
- https://github.com/rclone/rclone/issues/7603 (2024-01-27)
- https://forum.rclone.org/t/monti-a-desktop-gui-for-rclone-on-linux-mit/54504 (2026-11-15)
**rcloneDI**: preflight de credenciais por backend com mensagem clara (sem vazar segredo) e ação de reconectar.

## 11. Android/SAF: apps não enxergam os arquivos · alta
- https://github.com/rclone/rclone/issues/7851 (2024-05-16)
- https://forum.rclone.org/t/rsaf-rclone-on-android-an-android-storage-access-framework-document-provider-for-rclone/40045 (2023-07-17)
- https://forum.rclone.org/t/mount-through-termux-is-successful-but-file-managers-cant-see-the-files/50317 (2025-03-04)
- https://forum.rclone.org/t/not-sure-rclone-mount-in-android-via-adb-root-might-cause-file-corrupt/54300 (2026-10-02)
- https://forum.rclone.org/t/what-is-the-status-of-rclone-mount-on-android/4578 (2018-01-13)
**rcloneDI**: o provider SAF nativo com escrita staged e colunas de estado é a resposta a essa lacuna.

## 12. Integração com gerenciador de arquivos fraca · média
- https://forum.rclone.org/t/rclone-vfs-mounts-using-autofs-and-rclonevfs-not-visible-in-nautilus-nor-bindable-in-docker-container/26725 (2021-09-27)
- https://forum.rclone.org/t/long-delay-in-mount-point-showing-up-on-windows/22672 (2021-03-06)
- https://forum.rclone.org/t/file-operations-load-endlessly-when-offline/34141 (2022-11-16)
**rcloneDI**: emblemas de estado + broker tornam o mount visível e operável de dentro do gerenciador.

## 13. Inconsistência multiplataforma (macOS FUSE, Windows WinFsp) · alta
- https://forum.rclone.org/t/macos-fuse-mount-contents-disappear-after-writes-while-using-vfs-cache/10566 (2019-06-22)
- https://forum.rclone.org/t/macos-catalina-and-fuse-mount-error/14958 (2020-03-17)
- https://forum.rclone.org/t/macos-rclone-mount-with-fuse-t-via-fskit/53608 (2026-03-31)
- https://forum.rclone.org/t/access-issue-on-windows-mount-pcloud-winfsp/53590 (2026-03-25)
- https://forum.rclone.org/t/windows-rclone-mount-refuses-pathname-mount-point-winfsp-issue/15264 (2020-03-30)
**rcloneDI**: expor o estado do mount por plataforma e diagnosticar FUSE/WinFsp/macFUSE.

## 14. Bisync: lockout, `--resync` obrigatório e risco documentado · média
- https://github.com/rclone/rclone/blob/master/docs/content/bisync.md (bisync docs; acesso 2026-12-20)
- https://github.com/rclone/rclone/issues/5676 (2021-10-08)
- https://github.com/rclone/rclone/issues/7603 (2024-01-27)
- https://github.com/rclone/rclone/issues/10362 (2026-11-16)
**rcloneDI**: mostrar lockout/conflito do bisync e preservar o lado perdedor antes de resync.

## 15. Permissões FUSE (`allow-other`/umask) escondem os arquivos de outros apps · média
- https://github.com/rclone/rclone/issues/2730 (2018-11-07)
- https://forum.rclone.org/t/rclone-mount-on-android-almost-there-but-permissions-bug/8494 (2019-01-28)
- https://forum.rclone.org/t/mount-through-termux-is-successful-but-file-managers-cant-see-the-files/50317 (2025-03-04)
**rcloneDI**: diagnóstico de permissões do mount (owner/umask/allow-other).

## Síntese do eixo

Dores mais repetidas e melhor sustentadas: **estado invisível ou mentiroso do mount**, **uploads pendentes sem unmount seguro**, **cache VFS sem controle** e **ausência de UI para o que a CLI esconde**. Android/SAF e integração com gerenciador são as lacunas em que o rcloneDI tem diferenciais estruturais.
