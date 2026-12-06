# OBJETIVO — rclone-desktop-integration

**Natureza:** satélite da MDMV Dark Factory. Documento de produto, subordinado a `.specify/memory/constitution.md`, `../../STACK_TECNOLOGICA_MDMV.md`, `specs/001-rclone-desktop-integration/spec.md` e aos ADRs 0001–0004.
**Atualizado em:** 2026-12-05.

## 1. Propósito em uma frase

Dar ao usuário de `rclone` a experiência "OneDrive/Google Drive": ver, no painel e nos ícones do gerenciador de arquivos, se cada arquivo está local, remoto, parcial, pendente ou em upload — em Linux, macOS, Windows e Android — sem duplicar o estado operacional do rclone e sem exigir CLI.

## 2. Problema e usuário

O `rclone` resolve transporte e cache VFS, mas não oferece uma apresentação nativa do estado por arquivo. O usuário precisa interpretar respostas RC ou o terminal para saber se pode trabalhar offline. O produto-alvo é esse usuário em desktop e Android, não o operador de servidor.

## 3. Objetivo mensurável

| História | Resultado observável | Requisitos |
|---|---|---|
| P1 — Painel | estado canônico por arquivo, atualizado em ≤ 5 s (p95), UI responsiva | FR-001–FR-004, FR-014–FR-019, FR-022; SC-001, SC-007 |
| P2 — Overlays | mesmo estado no Explorer, Finder, Nemo, Nautilus e Dolphin, ≤ 5 s, sem varredura por arquivo | FR-005–FR-007; SC-002, SC-003 |
| P3 — Remotes | listar, adicionar, editar, remover, conectar e desconectar pela GUI, sem expor segredo | FR-010–FR-013; SC-005, SC-006 |
| P4 — Android | arquivos via `DocumentsProvider` (SAF), cache abrível, estado de upload, sem root/mount nativo | FR-020, FR-021; SC-002 |

Contrato de status: os dois formatos (fork `paths`/`statuses`; upstream `status`/`percentage`) convertem para o mesmo modelo; 20/20 casos de conformidade em ambos (FR-008/FR-009; SC-004).

## 4. Escopo

**Dentro:** domínio Rust puro, adaptadores RC/armazenamento, painel Tauri 2 + Svelte 5, overlays por SO, SAF Android, preferências locais, testes determinísticos e gates.
**Fora:** backend, login de usuário, banco local, telemetria, sincronização entre dispositivos, montagem nativa no Android, transferência de arquivos e criação de mounts (responsabilidade do rclone).

## 5. Invariantes de produto (não negociáveis)

1. Todo estado de arquivo passa por uma única porta (`StatusSource`); a apresentação nunca fala com RC/config do rclone.
2. Estado operacional (remotes, cache, uploads) pertence somente ao rclone; `StateStore` grava apenas `Preference`.
3. RC em loopback; bind não loopback sem autenticação é recusado antes de qualquer I/O.
4. Nenhum segredo em log, erro, relatório ou arquivo legível; credenciais com permissão restrita.
5. Preferências com escrita atômica `0o600`; sem SQLite, Postgres, ORM ou IdP neste cliente.
6. Contrato de status é trocável por configuração externa; o formato fork não é congelado como final.
7. Paths fora do mount são `Unmanaged`; symlinks só são seguidos se o destino estiver dentro do mount.
8. Diretórios grandes usam lotes (≤ 1 consulta por 50 entradas; ≤ 4 consultas por ciclo em 10k/200).

## 6. Critérios de sucesso

- SC-001/SC-003: p95 ≤ 5 s entre mudança no VFS e painel/overlay.
- SC-002: 4/4 plataformas e 3/3 gerenciadores Linux cobertos por contrato.
- SC-004: 20/20 casos nos dois contratos.
- SC-005: instalação limpa até primeiro estado real ≤ 10 min (mediana), ≥ 90% sem intervenção.
- SC-006: 100% das conexões em loopback/autenticadas; zero segredos encontrados.
- SC-007: 10k entradas / 200 visíveis com p95 ≤ 5 s e ≤ 4 consultas por ciclo.
- SC-008: três execuções consecutivas da regressão sem regressão funcional.

## 7. Anti-metas (o que este projeto nunca fará)

- Não será um cliente de sincronização nem um provedor de mount: não transfere arquivos, não cria FUSE, não substitui o rclone.
- Não duplicará estado operacional em banco local, nem introduzirá SQLite/Postgres/ORM/IdP no cliente.
- Não armazenará, exibirá ou registrará credenciais em claro.
- Não aceitará RC exposto fora de loopback sem autenticação.
- Não deixará painel, overlay ou SAF consultarem RC ou config do rclone diretamente.
- Não tratará o contrato do fork como estável nem exigirá mudança de apresentação quando o upstream mudar.
- Não fará varredura por arquivo em diretórios grandes.
- Não terá backend, login, telemetria de usuário final ou sincronização entre dispositivos nesta feature.
- Não usará o legado Python/GTK (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`) como runtime de produto.
- Não promoverá `dev → main`, release ou deploy de forma autônoma: decisão humana.

## 8. Autoridade e estado

Autoridade, da maior para a menor: constituição → stack MDMV → `spec.md`/`plan.md` → ADRs → `AGENTS.md`. O estado corrente e os gaps estão em `ROADMAP.md`; evidência em `.specify/validations/rclone-desktop-integration/evidence.md`. `[EV]` = comando + saída + data; `[NV]` = não verificado; nunca promover `[NV]` por inferência.

## 9. Estado verificado e o que falta (2026-12-05)

- **Git/topologia `[EV]`**: `origin/dev = 9f5493d` (PR #240, reconciliação `main -> dev` pós PR #238). `origin/main = e3fead3` (PR #238 mesclado). `origin/main` é ancestral de `origin/dev`; `origin/dev` está 2 commits à frente de `origin/main` (`main...dev = 0 2`). Worktree único (checkout principal); sem worktrees extras em `.specify/queue/worktrees/`. Checkout principal limpo exceto `M AGENTS.md` local desta sessão.
- **Última suíte consolidada `[EV]` registrada (STATE ciclo 038, 2026-12-04)**: `cargo nextest run --workspace --locked` **167/167**; crate Tauri **33/33** (11 suítes); `svelte-check` **246 arquivos, 0 erros, 0 warnings**; Vitest **74/74** (13 arquivos); Playwright **33/33**; `fmt` limpo, `clippy` sem achados. Ciclos posteriores registraram entregas com CI verde no head/PR (ex.: connect/disconnect PR #232, run 47517295012 SUCCESS; validação de nome de remote PR #239; release workflow PR #236) `[EV STATE/CI conforme ledger]`, mas este documento não consolida uma nova contagem total pós-ciclo-038.
- **Funciona hoje (evidência de código + testes/evidências registradas)**: painel P1 no navegador (mock/Vite) com dez estados, filtros, espectro, auto-refresh de 2 s single-flight, paths monitorados em `?paths=`, timestamp da última observação por arquivo, foco acessível na falha/recuperação, aviso FR-007 de overlay indisponível, tema claro/escuro e guia `/design-system`; pipeline Rust contra fixtures e servidores RC falsos em loopback; contratos fork/upstream 20/20; resposta chunked do RC; CRUD de remotes no adaptador RC; projeção de lifecycle; listagem read-only de remotes, lifecycle por remote via `/mount/listmounts`, criação, remoção, edição de parâmetros, conectar e desconectar remotes pela GUI (`create_remote`/`remove_remote`/`update_remote`/`mount_remote`/`unmount_remote`); validação de nome de remote no fluxo Tauri (`[EV]` código + PR #239). Workflow de release GitHub Actions existe (`.github/workflows/release.yml`), mas publicação/efeito de release permanecem `[NV]` neste ambiente.
- **P1 — falta**: estado fork consultado em daemon real ponta a ponta no app e p95 medido com RC real. (Integração permanente do adaptador no ciclo 043; descoberta automática no ciclo 044; janela Tauri real + transporte autenticado reais no ciclo 045 via `scripts/ci/tauri_real_smoke.sh` + CI, com degradação upstream honesta `[EV]`.)
- **P2 — falta**: todos os adaptadores de overlay (Explorer, Finder, Nemo, Nautilus, Dolphin), detecção real de capacidade e medição; hoje existem apenas a decisão pura de overlay, a agregação de capabilities (registro vazio) e o aviso de indisponibilidade.
- **P3 — falta**: fluxo de reconexão por comando (FR-018) e endurecimento/validação de cenários reais de mount FUSE (smoke local de mount falhou por permissão `fusermount3` no ambiente, `[NV]`). CRUD, lifecycle por remote, conectar e desconectar já existem no código/UI.
- **P4 — falta**: `DocumentsProvider`/SAF, projeto Kotlin, ponte de status e testes de dispositivo — 0%.
- **Validação/release — falta**: R4 com capturas SC-001–SC-008, regressão tripla, mediana SC-005 multi-plataforma (perna Ubuntu 24.04 atendida no ciclo 049: mediana CI 56,5s em n=8 instalações limpas, 100% sem intervenção; demais plataformas `[NV]`), R7 e deploy/efeito de release — `[NV]`/decisão humana. (Bundle instalável `.deb` entregue no ciclo 046 e corrigido para embedding release autocontido + probe na CI no ciclo 047 `[EV]`; anexação à release publicada segue decisão humana.) O tag `v0.1.0` existente é do legado Python, não deste produto.
- **Contagem**: 14 tarefas completas, 16 parciais e 10 intocadas de 40 (~55% ponderado por tarefa; ~38% por superfície de produto); 0 `[x]` porque falta `[EV]` por tarefa. Detalhe em `ROADMAP.md` §§2–3.
