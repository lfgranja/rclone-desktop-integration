# Avaliação Comparativa — desbloqueios autorizados (2026-11-30)

**Protocolo:** mdmv-dark-factory — avaliação comparativa com fontes primárias, critérios explícitos, veredito por opção, escolha única e ação 80/20.  
**Autoridade:** `AGENTS.md` do satélite, `.specify/memory/constitution.md` v1.3.0, HQ `AGENTS.md`, `STACK_TECNOLOGICA_MDMV.md`.  
**Autorização do operador (2026-11-30):** pesquisa e execução de todas as frentes listadas; extensões de file manager desenvolvidas internamente; dispositivo Android do operador via `adb`; este laptop como laboratório SC; neste repositório `deploy` = `release`; B9 autorizado somente com `[EV]` por tarefa. R4/R7 continuam exigindo capturas reais e decisão humana. Nenhum merge em `main`, deploy, auto-merge, relaxamento de gate/policy/baseline ou aprovação inferida por agente.

## 1. Critérios e escala

`score = impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, notas 0–5, denominador 3125. `5` em esforço/risco significa **menor** esforço/**menor** risco. Filtros eliminatórios do dark factory aplicados depois do score: (1) consumidor real observável; (2) capacidade observada `[EV]`, não `[NV]`; (3) nenhuma frente pode promover `[NV]` a `[EV]` por inferência.

## 2. Scorecard das frentes

| Frente / opção | Tupla | Score | Veredito | Filtro de capacidade/consumidor |
|---|---|---:|---|---|
| **Tauri/painel real — command read-only de status (T017/T018)** | (5,5,4,4,4) | **1600** | **GO — escolhida** | Probe GREEN `[EV]` em `ce97e00`; painel, `StatusService` e portas já `[EV]`; rclone 1.75.2 e FUSE locais `[EV]`. Impacto/fechamento ajustados de 4/3 para 5/4 porque esta frente é o consumidor real que destrava SC-001/003 e dá sentido a overlays/SAF. |
| Connect/disconnect — lifecycle local em Rust | (5,5,4,4,5) | 2000 | CONDICIONAL | Sem consumidor real até existir a ponte Tauri; nenhum endpoint RC documentado (`rclone.org/rc`, source `rcserver.go`, #8779). Não inventar DOI. |
| Overlays — `Nautilus.InfoProvider` in-house | (5,5,4,5,4) | 2000 | CONDICIONAL | API oficial existe, mas `nautilus` **não está instalado** neste laptop ([EV] `command -v`); capacidade local `[NV]` até instalação/harness. Dolphin existe, mas ponto de extensão documentado `[NV]`. |
| B9 — crosswalk `T### → A###` | (4,5,4,4,5) | 1600 | CONDICIONAL | Autorizado, barato e sem risco de gate; porém é meta-trabalho e não cria consumidor de produto. Fica como próximo work item após o bridge. |
| SAF Android — `DocumentsProvider` mínimo sobre `StatusSource` | (4.5,4.5,3.5,4,4) | 1134 | CONDICIONAL | `adb devices` não listou dispositivo ([EV] 2026-11-30T00:01:47Z); `gradle`/`kotlinc` ausentes ([EV]). API 37 tem `COLUMN_CONTENT_SYNC_STATE_FLAGS`; API do aparelho ainda `[NV]`. |
| SC-001–008 — laboratório Linux neste laptop | (5,4,3,4,4) | 960 | CONDICIONAL | `rclone v1.75.2`, `/dev/fuse`, `fusermount3`, KDE/Dolphin presentes `[EV]`; sem bridge real, SC-001/003/008 não podem ser capturados de ponta a ponta. |
| R4 agora | (3,2,2,3,2) | 72 | NÃO | Exigiria promover `[NV]` a `[EV]`; proibido. |
| R7/release agora | (2,3,1,2,2) | 24 | NÃO | Depende de R4 aprovado e decisão de release. |

## 3. Escolha e justificativa

**Escolha: Tauri/painel real, command read-only de status (T017/T018).**

O score bruto de connect/disconnect e Nautilus empatou em 2000, mas ambos falham no filtro de consumidor/capacidade observada: o primeiro não tem consumidor real sem a ponte; o segundo não tem Nautilus instalado aqui. O bridge tem capacidade `[EV]` (probe #166), consumidor `[EV]` (painel/e2e existentes), portas e serviços `[EV]`, e é pré-condição para tornar mensuráveis SC-001/003/008. É a ação de maior fechamento downstream por menor risco de policy.

## 4. DoD do ciclo 022

1. Pré-condição: PR #166 com check `verify.sh (MDMV satellite gate)` GREEN no head exato; sem merge em `main`.
2. RED antes do código: teste Rust do command e caso Playwright/E2E mostrando ausência de `query_status`.
3. `apps/desktop/src-tauri/src/commands/status.rs` com `#[tauri::command] async fn query_status`, estado via `Arc<dyn StatusSource>` + `StatusService`, DTO sanitizado; nenhuma chamada síncrona à origem na interação da UI.
4. Frontend troca o mock por `invoke('query_status')` pela mesma interface; sem fallback silencioso.
5. Capabilities least-privilege, `AppManifest::commands`, CSP restritivo (`connect-src ipc:`), sem `remote.urls`, sem segredo em IPC/log/erro.
6. `bash verify.sh` verde sem relaxar gate; check remoto GREEN no SHA exato; ACR sem bloqueios; capturas A70+ `[EV]`.
7. Fora de escopo: R4/R7/release, overlays, SAF, connect/disconnect e marcação de T001–T039.

## 5. Rollback

Reverter os commits do ciclo 022 em `dev`, preservando PR #166 e todos os gates, baselines, ADRs, políticas e proteções. Nenhum `[NV]` é promovido por este documento.

## 6. Fontes primárias

- `https://v2.tauri.app/develop/calling-rust/`, `/security/capabilities/`, `/security/permissions/`, `/security/csp/`, `/develop/state-management/` (acesso 2026-11-29).
- `https://rclone.org/rc/`, `https://rclone.org/commands/rclone_mount/`, `https://github.com/rclone/rclone/issues/8779` (acesso 2026-11-29).
- `https://developer.android.com/guide/topics/providers/create-document-provider`, `/reference/android/provider/DocumentsContract.Document`, `/build/releases/gradle-plugin`, `/tools/adb` (acesso 2026-11-29).
- `https://gnome.pages.gitlab.gnome.org/nautilus/iface.InfoProvider.html`, `https://developer.apple.com/documentation/findersync`, `https://learn.microsoft.com/en-us/windows/win32/shell/how-to-implement-icon-overlay-handlers` (acesso 2026-11-29).
- Locais: `specs/001-rclone-desktop-integration/{spec.md,tasks.md,plan.md}`, `.specify/memory/constitution.md`, `.specify/validations/.../{validate.md,release.md,evidence.md,test-roadmap.md}`, `docs/adr/0001..0004`, `apps/desktop/src-tauri/.specify/validations/.../evidence.md:229-240`.
