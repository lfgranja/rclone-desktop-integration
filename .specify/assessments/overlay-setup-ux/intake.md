# Idea Intake: Ativação de integrações na instalação/primeira execução

- **Slug**: overlay-setup-ux
- **Created**: 2026-12-07
- **Source**: operador (sessão 2026-12-07) + código local (`overlay_support`, plugin Dolphin do ciclo 055) + assess anterior `.specify/assessments/overlay-integrations/`
- **Type**: refinement / extension da story P2 (overlays) e do fluxo de instalação (M6)

## Idea (as captured)

> Durante a instalação ou na primeira execução, perguntar para quais integrações disponíveis ativar o rcloneDI (tanto pelo aplicativo — Dolphin, Nemo, Nautilus, Explorer, etc. — quanto para o computador atual, verificando no sistema), e já ter embarcado os plugins (offline) ou fazer o download nesse momento (seria direto dos releases do GitHub?).

## Restated

O produto deve, no primeiro contato (instalador ou first-run):

1. **Detectar** o que existe nesta máquina: gerenciadores de arquivos instalados (Linux: Dolphin, Nautilus, Nemo, Caja, Thunar, PCManFM(-Qt)) e as plataformas de shell presentes (Windows Explorer, macOS Finder); eventualmente também a versão/ABI dos hosts.
2. **Perguntar** ao usuário quais integrações ativar (opt-in explícito, com padrões sensatos e opção "não perguntar de novo"), tanto por aplicativo quanto para "o computador atual".
3. **Aprovisionar** os plugins: embarcados no pacote (offline, funciona sem rede) ou baixados na hora de um canal oficial (releases do GitHub?) com integridade/assinatura verificável.
4. **Instalar/desinstalar** por usuário quando o host permitir, sem root para a extensão, e refletir a escolha no estado de capacidade do painel (FR-007/T026).
5. Manter o painel funcional se nada for ativado.

## Origin & Context

- **Trigger de produto**: o assess de overlays (PR #274) aprovou o spike Dolphin **e** o publicador da projeção; o plugin existe em `shell_integration/dolphin/` (ciclo 055/#280) e a detecção real de capacidade foi mergeada como `6530a93` (#286). O próximo passo natural é o **fluxo de ativação** pedido pelo operador.
- **Trigger de distribuição**: hoje `COMPILED_OVERLAY_ADAPTERS` é vazio e o plugin **não** é empacotado pelo app; instalar é manual e requer `QT_PLUGIN_PATH` no Fedora `[EV]` README do spike. O bundle `.deb` existe (ciclos 046/047/053) e há workflow de release (efeito `[NV]`).
- **Autoridade**: constituição v1.3.0 (VII: sem duplicar estado, sem segredo; FR-007 degradação honesta), `specs/001-rclone-desktop-integration/spec.md` (FR-005–FR-007, SC-002/SC-003), ADR 0005 (projeção) e assess `overlay-integrations` (Windows DEFER/AVOID COM, macOS DEFER, Android P4).
- **Restrição de ambiente**: só Dolphin está instalado neste host; Windows/macOS/Android não têm ambiente local.

## First-Glance Unknowns

- `[NV]` Como outros clients (Nextcloud, Dropbox, OneDrive, Insync, Seafile) detectam gerenciadores e conduzem a escolha; há padrão de UI consagrado?
- `[NV]` Práticas de empacotamento: embarcar todos os plugins vs subpacotes vs download; tamanho, licenças, assinatura, atualização.
- `[NV]` GitHub Releases é canal aceitável para binários de plugin (integridade, rate limits, air-gap)? Alternativas: subpacotes do distro, Flatpak extensions, MSI features, appex no bundle.
- `[NV]` Mecanismos de detecção confiáveis por gerenciador (binário, `.desktop`, D-Bus, diretório de plugins) e como não prometer integração a quem não tem o host.
- `[NV]` UX de consentimento: perguntar na instalação (nem sempre há UI), no first-run, ou ambos; re-perguntar quando o ambiente muda.
- `[EV]` Base de código: `overlay_support` já agrega adaptadores compilados + detectados; o painel mostra aviso FR-007 quando nada está disponível; o plugin Dolphin lê a projeção do ADR 0005.
