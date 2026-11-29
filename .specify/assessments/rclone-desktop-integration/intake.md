# Idea Intake: Integração desktop multiplataforma para rclone com overlays e painel de status

- **Slug**: rclone-desktop-integration
- **Created**: 2026-11-28
- **Source**: pasted text + codebase pointer
- **Type**: new-capability

## Idea (as captured)

> "GUI multiplataforma (Linux, macOS, Windows, Android) para rclone, no espírito de OneDrive/Google Drive: overlays de status de cache/upload no file manager + painel de status. Stack adotada: `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` — Rust no domínio, Tauri v2 + Svelte 5 Runes na GUI principal, portas/adaptadores para todo serviço. Exceção documentada: painel de status em eframe/egui (spike autorizado), NÃO substitui a GUI principal. Projeto anterior: https://github.com/lfgranja/rclone-desktop-integration (Python/GTK, extensões Nemo/Dolphin/Nautilus, `rclone_rc_client/`, `rclone-vfs-native-library/`). Spike atual renomeado: `/home/luis/development/MDMV/projetos/rclone-desktop-integration-egui/` (commit `bcef041`)."

URLs citadas no texto, sanitizadas (sem userinfo, query ou fragment): `https://github.com/lfgranja/rclone-desktop-integration`, `https://github.com/rclone/rclone/issues/8779`. Nenhuma URL foi buscada neste estágio: as fontes são reutilizadas do contexto normativo da factory ([NV] para conteúdo remoto não revalidado aqui). Host `github.com` é allowlisted pelo protocolo; os demais hosts citados nas seções seguintes não foram buscados em modo automatizado.

## Restated

Propõe-se construir uma aplicação GUI multiplataforma para rclone que combine um painel de status com overlays de estado de cache/upload dentro do gerenciador de arquivos, cobrindo desktop e Android. A ideia fixa previamente a stack (Rust no domínio, Tauri v2 + Svelte 5 Runes na GUI principal, adaptadores para serviços) e autoriza apenas um painel de status em eframe/egui como exceção, sem substituir a GUI principal.

## Origin & Context

- **Raised by**: [NEEDS CLARIFICATION: solicitante original da ideia na factory; o texto capturado não nomeia o autor da solicitação]. Contexto local: factory `mdmv-dark-factory`, wave 1 do satélite `rclone-desktop-integration`.
- **Trigger**: [EV] formalização da stack MDMV (2026-11-19) e ratificação da constituição do projeto (v1.2.0, 2026-11-23) criando a exigência de portas/adaptadores; [EV] spike `rclone-desktop-integration-egui` renomeado e com commit `bcef041` (`feat: add egui status panel spike`); [NV] projeto anterior em Python/GTK com extensões Nemo/Dolphin/Nautilus.
- **Codebase pointer**: `/home/luis/development/MDMV/projetos/rclone-desktop-integration/` (workspace SDD, sem código-fonte de aplicação) e `/home/luis/development/MDMV/projetos/rclone-desktop-integration-egui/` (spike autorizado).

## First-Glance Unknowns

- [NEEDS CLARIFICATION: Qual é o contrato estável do endpoint de status do rclone (`vfs/file-status`, `vfs/dir-status`, taxonomia de estados), e qual é a resposta final do @ncw à proposta em https://github.com/rclone/rclone/issues/8779?]
- [NEEDS CLARIFICATION: O painel egui é definitivamente uma exceção temporária ou poderá evoluir para substituir a GUI principal? (O texto capturado proíbe a substituição.)]
- [NEEDS CLARIFICATION: Quais são as APIs e permissões reais de overlay em Windows Explorer, macOS Finder, Nemo/Nautilus/Dolphin e Android, e o que é verificável em cada plataforma?]
- [NEEDS CLARIFICATION: Como a integração Android deve funcionar na prática — `DocumentsProvider` (SAF) é a única via viável para o "espírito OneDrive" no Android?]
- [NEEDS CLARIFICATION: Como o RC do rclone será protegido (bind loopback, autenticação, armazenamento de segredos) e quais dados sensíveis aparecem no painel?]
- [NEEDS CLARIFICATION: Existe demanda quantificada (usuários, tickets, métricas de uso) além do spike e do projeto anterior?]
- [NEEDS CLARIFICATION: O primeiro release inclui as quatro plataformas ou entrega desktop primeiro e Android depois?]
