# Sources — eixo 2: funcionalidades esperadas de um gerenciador de nuvem

- **Pergunta decisória**: o que concorrentes (e drives nativos) oferecem que usuários de um "gerenciador de nuvem montada" esperam?
- **Selos**: `[EV]` = confirmado no site/doc oficial; `[NV]` = não confirmado. EN e ES verificados; DE/FR/JA/ZH não verificados `[NV]`.
- **Executado por**: subagente de pesquisa (evidência apenas), 2026-12-20.

## Fontes (acesso 2026-12-20)

- **S1** · Cyberduck Documentation · https://docs.cyberduck.io/cyberduck/
- **S2** · Mountain Duck · https://mountainduck.io/
- **S3** · ExpanDrive · https://www.expandrive.com/
- **S4** · Air Explorer (EN) · https://www.airexplorer.net/en/ ; (ES) · https://www.airexplorer.net/es/
- **S5** · RaiDrive · https://www.raidrive.com/
- **S6** · MultCloud · https://www.multcloud.com/product.html
- **S7** · GoodSync Features · https://www.goodsync.com/features
- **S8** · Google Drive for desktop Help · https://support.google.com/drive/answer/10838124
- **S9** · OneDrive Files On-Demand · https://support.microsoft.com/en-us/onedrive/save-disk-space-with-onedrive-files-on-demand-for-windows
- **S10** · Dropbox online-only · https://help.dropbox.com/sync/make-files-online-only ; Dropbox sync · https://www.dropbox.com/features/sync
- **S11** · Nextcloud Desktop Client · https://github.com/nextcloud/desktop
- **S12** · RcloneView · https://rcloneview.com/features

## Navegação e visualização

1. **Navegador unificado multi-nuvem/multi-conta** (Air Explorer, MultCloud, RaiDrive, Cyberduck bookmarks · S4, S6, S5, S1) · valor **alto** · esforço **médio**.
2. **Montagem como disco/volume nativo** (Mountain Duck, ExpanDrive, RaiDrive, RcloneView · S2, S3, S5, S12) · **alto** · **baixo**.
3. **Preview e streaming de mídia** (Cyberduck QuickLook, Mountain Duck, RcloneView streaming · S1, S2, S12) · **médio** · **médio**.
4. **Painel de detalhes/metadados** (Cyberduck Info/ACL, Mountain Duck quota como espaço do volume · S1, S2) · **médio** · **médio**.

## Ações sobre arquivos

5. **Menu de contexto no gerenciador** (Mountain Duck, Cyberduck, Air Explorer · S2, S1, S4) · **alto** · **médio**.
6. **Links de compartilhamento** (Cyberduck URLs assinadas, Mountain Duck, Air Explorer · S1, S2, S4) · **médio** · **médio**.
7. **Criptografia client-side** (Cyberduck/Mountain Duck Cryptomator, Air Explorer, RcloneView · S1, S2, S4, S12) · **médio-alto** · **médio**.
8. **Bloqueio de arquivo e resolução de conflitos** (Mountain Duck file locking, GoodSync · S2, S7) · **médio** · **alto**.
9. **Histórico de versões e restauração** (Mountain Duck versões S3, MultCloud, GoodSync · S2, S6, S7) · **médio** · **alto**.

## Transferências e automação

10. **Fila de transferências com progresso, histórico e retry** (Cyberduck activity, Mountain Duck, RcloneView · S1, S2, S12) · **alto** · **médio**.
11. **Cópia servidor-a-servidor / nuvem-nuvem** (Cyberduck Copy entre servidores, MultCloud, Air Explorer · S1, S6, S4) · **alto** · **baixo**.
12. **Agendamento de jobs recorrentes** (Air Explorer, MultCloud, RcloneView, GoodSync · S4, S6, S12, S7) · **alto** · **médio**.
13. **Espelhamento vs sincronização bidirecional** (Air Explorer, MultCloud, GoodSync, Cyberduck · S4, S6, S7, S1) · **alto** · **médio**.
14. **Verificação de integridade pós-cópia** (GoodSync MD5/conteúdo · S7; segunda fonte `[NV]`) · **médio** · **baixo**.
15. **Transferências paralelas/multithread** (Air Explorer, ExpanDrive · S4, S3) · **médio** · **baixo**.

## Busca

16. **Busca unificada entre contas/nuvens** (Air Explorer, Google Drive · S4, S8) · **médio-alto** · **alto**.

## Segurança e acesso

17. **Credenciais gerenciadas + montagem somente-leitura** (ExpanDrive OAuth/SSH, RaiDrive read-only, Cyberduck perfis · S3, S5, S1) · **alto** · **baixo**.

## Integração com o SO

18. **Arquivos online-only / sync seletivo com pin offline** (OneDrive, Dropbox, Google Drive, Mountain Duck, ExpanDrive · S9, S10, S8, S2, S3) · **alto** · **alto**.
19. **Integração nativa Finder/Explorer: ícones de status, tray e autostart** (Mountain Duck, ExpanDrive, Nextcloud, OneDrive/Dropbox · S2, S3, S11, S9) · **alto** · **baixo**.
20. **Acesso móvel / app companion** (MultCloud, OneDrive, Dropbox; rcloneDI já tem provider SAF · S6, S9, S10) · **médio** · **médio**.

`[NV]`: detalhe de checksum no Cyberduck; páginas em DE/FR/JA/ZH; paridade mobile iOS do rcloneDI.
