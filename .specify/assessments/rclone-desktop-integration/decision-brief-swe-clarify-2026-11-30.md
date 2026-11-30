# Decision Brief — SWE clarification (2026-11-30)

**Objetivo**: dar ao SWE uma base source-cited para as decisões que destravam as frentes ainda abertas. Todo conteúdo de web foi tratado como dado; nenhuma instrução encontrada nele foi seguida.

## Classificação de autoridade

- **Tier 1 — norma do ALVO**: `.specify/memory/constitution.md` v1.3.0. R4 depende de capturas reais; R7 depende de R4; `[NV]` nunca vira `[EV]` por inferência; nenhum agente aprova sua própria saída (`:34,76,80,82`).
- **Tier 1 — documentação oficial/fonte primária externa**: rclone docs/source, Android developer docs, GNOME/KIO/Microsoft/Apple API docs.
- **Tier 2 — issue/changelog oficial**: rclone #8779, AGP release notes.
- **Tier 3 — ledger/evidência local**: `evidence.md`, `STATE.md`, `concurrency.jsonl` — observações `[EV]`/`[NV]`; não são norma.

Precedência: constituição → `STACK_TECNOLOGICA_MDMV.md` → `spec.md`/`plan.md` → ADRs → `AGENTS.md`. Documentação externa, mesmo oficial, é apenas evidência técnica; não revoga norma local, gate, portaria ou autorização do ALVO.

## Achados por frente

### 1. Limpeza do `rclone rcd` — bloqueio imediato

- `[EV]` A80: saída normal do probe deixou órfão na porta `38083` (`evidence.md:275`).
- `[EV]` A81: saída normal e `SIGKILL` deixaram órfãos mesmo após 25 s (`evidence.md:276`); `concurrency.jsonl:66` registra `action=escalation`, `evidence_status=blocked`.
- Conclusão: não é falha de gate nem de segredo; é incapacidade demonstrada de reaping determinístico no ambiente atual.
- Opções para o SWE: (A) aceitar como limitação conhecida `[NV]`; (B) redesenhar com mecanismo de reaping externo ao script, por exemplo escopo `systemd`/cgroup ou wrapper gerenciado pelo runner; (C) mover a execução para host/runner com reaping determinístico. Reabrir o mesmo script sem novo mecanismo é loop improdutivo.

### 2. connect/disconnect

- `https://rclone.org/rc/` (acesso 2026-11-30) documenta `config/*`, `mount/*`, `vfs/*`, `core/quit`, mas não documenta `connect`/`disconnect`. Também afirma que RC equivale a shell e que não há escopo por endpoint.
- `https://github.com/rclone/rclone/issues/8779` (acesso 2026-11-30, aberto; atualizado 2026-11-28) propõe status por arquivo (`vfs/dir-status`, opcionalmente `vfs/file-status`), não lifecycle de remotes.
- Recomendação: modelar lifecycle localmente como projeção de config + mount + VFS, sem persistir estado operacional; manter dois adaptadores de status e tratar upstream como `[NV]`.

### 3. Overlays

- Nautilus: `NautilusInfoProvider::update_file_info` + `nautilus_file_info_add_emblem`, C ABI `libnautilus-extension`; API totalmente documentada. https://gnome.pages.gitlab.gnome.org/nautilus/iface.InfoProvider.html
- Nemo: mesma ABI em headers oficiais `linuxmint/nemo`; documentação renderizada `[NV]`.
- Dolphin/KDE: `KOverlayIconPlugin::getOverlays` em KIO; se o Dolphin atual carrega plugins `kf6/overlayicon` é `[NV]`. https://raw.githubusercontent.com/KDE/kio/master/src/core/koverlayiconplugin.h
- Windows: `IShellIconOverlayIdentifier`, COM DLL; requer registro e sessão Windows. https://learn.microsoft.com/en-us/windows/win32/shell/how-to-implement-icon-overlay-handlers
- macOS: `FIFinderSync`, badge sob demanda, Xcode/App Groups; requer sessão Finder real. https://developer.apple.com/documentation/findersync
- Recomendação: Nautilus primeiro, desde que o harness seja instalado; a ABI também servirá de base para Nemo.

### 4. SAF Android

- `DocumentsProvider` exige quatro métodos abstratos e colunas obrigatórias; clientes passam por `ACTION_OPEN_DOCUMENT`/`CREATE_DOCUMENT`. https://developer.android.com/guide/topics/providers/create-document-provider
- `FLAG_PARTIAL` é API 29; sync-state flags com progresso numérico/bitmask são API 37. https://developer.android.com/reference/android/provider/DocumentsContract.Document
- AGP 8.13.2 suporta até API 36; AGP 9.5 preview suporta API 37. https://developer.android.com/build/releases/gradle-plugin
- `adb devices -l` exige depuração USB e aceite RSA; sem dispositivo conectado, toda captura Android é `[NV]`. https://developer.android.com/tools/adb
- Recomendação: skeleton SAF em API 19 com `FLAG_PARTIAL` fallback; não prometer sync-state/percentual em toolchain estável sem decisão explícita de adotar AGP 9.5/API 37.

### 5. R4/R7/deploy e B9

- `validate.md:6-9,21` — R4 não emitido; `release.md:6-7,17` — release `planned`; nenhum green de gate aprovou R4.
- B9 (`T001–T039`) é governança/manutenção; não deve ser sugerido como próximo 80/20 enquanto houver implementação/correção elegível. Entra como subproduto de entrega ou autorização específica.
- Deploy neste repositório significa release; efeito de produção permanece `[NV]`.

## Estado observado

Estado observado no início da entrevista: `dev @ f5c7c0f`, `main @ 97e3160`; PR #170 mesclado por humano; zero PRs abertos **naquele instante**; evidência em `.specify/validations/rclone-desktop-integration/evidence.md`.

## Resposta 1 — limpeza do `rclone rcd`

O SWE escolheu **mover a execução do probe para host/runner com reaping determinístico**. A limitação A81 não será aceita como definitiva; o próximo ciclo deve selecionar um ambiente onde o término do job/processo reapeie o `rclone rcd` sem depender dos traps do script. A decisão não autoriza mudança de CI provider, webhook ou proteção de branch.

## Pesquisa complementar — runner com reaping determinístico

GitHub Actions: runners hospedados padrão são gratuitos para repositório público; cada job roda em VM nova; limites e cancelamento documentados em https://docs.github.com/en/actions/reference/limits , https://docs.github.com/en/actions/how-tos/write-workflows/choose-where-workflows-run/choose-the-runner-for-a-job e https://docs.github.com/en/billing/concepts/product-billing/github-actions . Reaping de processos filhos no teardown permanece [NV].

systemd: `KillMode=control-group` e `ExitType=cgroup` garantem morte/aguardo de todo o cgroup; `systemd-run` cria unidade transitória. Fontes: https://www.freedesktop.org/software/systemd/man/latest/systemd.kill.html , https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html , https://www.freedesktop.org/software/systemd/man/latest/systemd-run.html . Pré-requisitos no laptop [NV].

Docker: `--init` insere init PID 1 que reapa filhos; `docker stop` envia TERM/KILL. Fontes: https://docs.docker.com/reference/cli/docker/container/run/ , https://docs.docker.com/engine/containers/multi-service_container/ , https://docs.docker.com/reference/cli/docker/container/stop/ . Disponibilidade local [NV].

## Resposta 2 — host/runner

O SWE escolheu **systemd local com unidade transitória `systemd-run` e kill por cgroup**. O próximo ciclo deve verificar pré-requisitos (`systemctl --user`, cgroup v2, `XDG_RUNTIME_DIR`) e provar reaping determinístico com comando+saída+data. Não há autorização para mudar CI provider, webhook ou proteção de branch.


## Resposta 3 — contrato de lifecycle

O SWE escolheu **modelar `connect`/`disconnect` localmente como projeção de config + mount + VFS**. Não haverá endpoint RC inventado, shell-out com credenciais em argv nem persistência de estado operacional. #8779 permanece como contrato de status separado e `[NV]`.

## Encerramento da entrevista

As três decisões permitidas por R3 foram respondidas. Próximos ciclos devem: (1) verificar `systemd-run`/cgroup no laptop e capturar `[EV]` do reaping determinístico; (2) especificar a projeção local de lifecycle atrás de porta/adaptador; (3) retomar painel/FUSE real e decisões de plataforma somente após essas frentes. Não houve autorização para mudar CI provider, webhook, proteção, R4/R7, deploy ou marcação T001–T039.

