# Problem Definition: Android write path no provider SAF

- **Slug**: android-write
- **Created**: 2026-12-19
- **Inputs used**: intake.md · research.md

## Problem Statement

O provider SAF Android só lê: um usuário Android consegue navegar e abrir arquivos dos remotes rclone, mas não consegue criar, editar, renomear ou apagar documentos pela DocumentsUI ou por qualquer app que use SAF. Falta a metade "gerenciar" da experiência, e o "estado de upload" previsto no P4 fica inalcançável.

## Affected Users & Stakeholders

- Usuário Android com remotes rclone configurados.
- Apps SAF que esperam um `DocumentsProvider` gravável (editores, gerenciadores).
- O projeto: completude do P4 em `OBJETIVO.md`.

## Goals

- G1: expor operações SAF de escrita (criar, apagar, renomear, abrir para escrita) com a **mesma validação de path** da leitura e **fail-closed** (falha nunca deixa o destino corrompido).
- G2: refletir o estado de upload nas colunas canônicas (`mdmv_state`/`mdmv_percentage`) quando o fonte souber; nunca inventar estado.
- G3: nenhuma credencial nem estado operacional no provider; toda operação passa pelo engine em processo.
- G4: provas determinísticas (JVM/Robolectric) e instrumentadas no device.

## Non-Goals

- Motor de sincronização, resolução automática de conflitos, upload em background depois que o SAF fecha o descritor (além do ciclo de vida do FD).
- UI de status por arquivo (item deferido separado, gatilho próprio).
- Overlays Windows/macOS, mudanças no desktop.
- Gestão de conta/permissões do provedor de nuvem.

## Success Metrics

- Pela DocumentsUI num remote real: criar arquivo, apagar, renomear e editar conteúdo funcionam.
- Falha no meio de uma escrita deixa o arquivo original intacto (teste determinístico).
- Zero segredos no provider; nenhuma API nova fora do engine.
- Testes JVM verdes + instrumentados no device para os caminhos críticos.

## Cost of Inaction

Android permanece read-only; o P4 fica incompleto; o usuário precisa de outra ferramenta para alterar arquivos.

## Open Questions

- Qual superfície de escrita o AAR pinado registra `[NV]` — resolvida na fase de implementação, com condição no `go`.
- Estratégia de conteúdo: staging × streaming (ver `concept.md`).
