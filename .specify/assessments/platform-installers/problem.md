# Problem — Instaladores por plataforma a partir do release único

- **Slug**: platform-installers
- **Inputs used**: `intake.md` (NC-1..NC-3) · `research.md` (5 eixos, `sources/`) · evidências dos ciclos 147–151 do repo

## Problema (espaço do problema, sem solução)

Hoje a release publica **um único instalador Linux `.deb`** e nenhum artefato para Fedora/RPM, Windows, macOS ou Android. Consequências observáveis:

1. Usuário Fedora/RPM não tem instalador nativo: ou converte o `.deb` manualmente, ou compila da fonte (toolchain + deps).
2. Mesmo com o app instalado nesses ambientes, o plugin Dolphin empacotado (build Fedora 45) **não carrega num runtime Qt 6.11** do Fedora 44 — falha de símbolo em tempo de carga, invisível na instalação.
3. O gate de release decide "precisa construir?" olhando **só a presença de `.deb`**: qualquer formato futuro ausente seria silenciosamente pulado num rerun.
4. Windows/macOS/Android não têm canal de instalação algum — e as pernas próprias (portabilidade do código, broker no macOS, projeto Android) ainda não existem.

## Affected Users & Stakeholders

- Usuário Fedora/RPM (RPM nativo; hoje: conversão manual ou fonte) — evidência de fricção: lab interno do ciclo 149 `[EV]`; demanda externa por este app `[NV]`.
- Usuário Dolphin em Fedora 44 (plugin não carrega com o artefato atual) `[EV]`.
- Operador/mantenedor (release e suporte: hoje 1 formato, assets e reruns presos ao `.deb`) `[EV]`.
- Futuros usuários Windows/macOS/Android — nenhum artefato alcançável hoje `[EV]` (ausência de assets é leitura direta do workflow).

## Evidência do problema

- Asset único `.deb`: `release.yml` job `ubuntu-latest`, gate por substring `.deb`, upload só `*.deb` `[EV]`.
- Incompatibilidade descendente Qt: artefato fedora:45 exige `Qt_6.12`; host 6.11.3 reporta `version 'Qt_6.12' not found`; build fedora:44 sem o aviso `[EV]` (ciclo 149).
- Windows não compila (APIs Unix em 3 arquivos); macOS 79/80 na suíte executada com falha do broker a diagnosticar `[EV]` (ciclo 150).
- Android: venue de emulador provada, projeto inexistente `[EV]` (ciclo 151).

## Goals

- Cada plataforma-alvo com instalador nativo publicado na mesma release versionada.
- `.rpm` funcional em Fedora 44 **e** 45 sem o usuário empacotar dependências à mão (piso de build declarado e provado).
- Nenhum formato futuro silenciosamente ausente: o gate de build olha por formato.
- Nenhum artefato publicado quebrado por construção (portabilidade/assinatura são pré-condições nomeadas, não promessas).

## Non-Goals

- Paridade de produto com OneDrive/Drive/Dropbox (escopo do assess `max-parity-experience-rclone`, já fechado).
- Implementar Explorer/Finder Sync/SAF neste assess (são as fatias condicionadas).
- Assinar/notarizar Windows/macOS como parte da primeira fatia (decisão/custo próprios, nomeados no premortem).
- Telemetria de instalação/uso para "medir demanda" (vedada por desenho).

## Success Metrics

- `.rpm` publicado instala limpo (probe em container Fedora 44 **e** 45) e o plugin Dolphin carrega nas duas.
- Rerun de release ignorado por formato já presente (gate por asset esperada por formato, não um-a-todos).
- Nenhum job de release verde com artefato que não carrega no seu piso declarado (prova por `ldd`/install probe por formato).
- Sinais públicos pós-release (downloads por formato, issues de terceiros) registrados sem telemetria.

## Cost of Inaction

- Usuário Fedora segue em conversão manual/build de fonte — e, com o `.deb` atual, **sem emblemas do Dolphin** no F44 (falha silenciosa pós-instalação) `[EV]`.
- Cada release futura continua mono-formato: qualquer formato agregado depois nasce com o gate cego para ele.

## Restrições (constitucionais/locais nomeadas)

- Sem telemetria, sem conta/backend (anti-metas do produto); release/deploy e merge em `main` são atos do SWE.
- Gates determinísticos do repo não se relaxam para "passar" uma plataforma: probe opt-in não vira gate sem decisão própria.
- Custo R$0 de CI: apenas runners standard de repo público; larger runners e assinaturas pagas (Apple US$99/ano, cert. Windows) exigem decisão explícita — premortem F4/F5 `[EV]`.
- Sandbox/Flatpak: restrições de categoria e interação com broker/plugin-host não testadas `[NV]` — não é atalho silencioso.

## "Pronto" parece (comportamento observável)

- A mesma tag publica `.deb` + `.rpm` (e, nas fatias seguintes, `.exe`/`.dmg`/`.apk`), cada um instalando e **carregando** no seu ambiente-alvo declarado.
- Fedora 44 e 45 instalam o `.rpm` nativo e veem emblemas do Dolphin.
- Um rerun com `.rpm` presente e `.deb` ausente reconstrói só o que falta.
