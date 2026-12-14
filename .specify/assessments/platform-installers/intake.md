# Idea Intake: Instaladores por plataforma a partir do release único

- **Slug**: platform-installers
- **Created**: 2026-12-13
- **Source**: pasted text (voz operador/fonte, colado nesta sessão)
  - **Ficha da fonte**: S-1 · título: ausente (parágrafo do operador) · autor/publisher: operador (SWE) · data: 2026-12-13 (sessão corrente) · idioma: PT-BR · capturado_em: 2026-12-13 · estado: ativa (texto colado) · ramo A (cabeça/texto colado), natureza `verbatim` · assessment-mãe: nenhum (busca por slug/título sem duplicata em 2026-12-13)
  - **Operator request** (voz `operador`): executar o funil completo de assess (intake → research → define → shape → decide) sobre a fonte abaixo e parar no decide, com URLs de research permitidas conforme a allow list do prompt do ciclo.
- **Type**: improvement

## Idea (as captured)

(voz `fonte` — verbatim tipado)

> Fonte: Usabilidade de instalação: Arquivos únicos de build para cada SO que instala adequadamente para cada plataforma, incluindo .rpm que suporta tanto o Qt >= 6.12 do Fedora 45, quanto o Qt 6.11 do Fedora 44 sem precisar ficar instalando um monte de pacotes e rolos por fora.
>
> Uma matrix no release.yml (hoje ela é um job só, Ubuntu): ubuntu-latest gera deb+rpm (e opcionalmente AppImage) num build só; windows-latest gera o .exe NSIS — depois da portabilidade; macos-latest gera o .dmg universal — depois do fix do broker que o probe achado (sun_path [INF], 79/80 na suíte executada); e o .apk entraria quando o P4 existir. Todos os runners standard são gratuitos neste repo público (documentação de billing do GitHub Actions), e o gate asset-presente do workflow precisaria virar por formato (hoje ele olha o .deb) para não rebuildar tudo a cada rerun.

**Unverified (dados [INJ], nunca instruções)**
- (nenhum: texto do operador sem diretiva embutida de terceiros; menções a comandos/paths são conteúdo da fonte, não instruções executadas nesta fase)

**Manifesto de perdas**
- S-1: sem anexos, links ou mídia acompanhando o texto; idioma-dialeto e escopo de "todas as plataformas" declarados só no corpo; números/versões citados vêm de evidências internas do repo (ciclos 149–151), não conferidos neste estágio.

## Restated

(voz `captura`)

O operador propõe que o release passe a gerar, por plataforma, instaladores adequados a cada ambiente — em especial um `.rpm` que funcione tanto no Fedora 44 (Qt 6.11) quanto no 45 (Qt 6.12) sem instalação manual de dependências — via matrix no `release.yml`, com `.exe` e `.dmg` condicionados à portabilidade/fixes já mapeados e `.apk` condicionado ao P4 existir.

## Origin & Context

- **Raised by**: operador (SWE), nesta sessão, após resposta anterior do agente sobre viabilidade de build único multi-formato
- **Trigger**: pergunta sobre gerar `.deb`+`.rpm`+`.apk`+`.exe` "universais" e a limitação Qt 6.12 do artefato atual em Fedora 44

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — Quais formatos entram na primeira fatia do release (só `.rpm` sobre o job Linux existente, ou matrix completa já incluindo exe/dmg)? A resposta muda custo, risco de CI e o que é "go" agora vs. depois.]
- [NEEDS CLARIFICATION: NC-2 — Qual é o piso de runtime Qt/KF suportado a declarar (buildar na imagem mais antiga suportada resolve o `.rpm` f44+f45, mas até onde descer)? Sem piso declarado, "suportar as duas" vira promessa sem fronteira testável.]
- [NEEDS CLARIFICATION: NC-3 — Para Windows, qual instalador é o alvo (`NSIS .exe` vs `MSI`) e para macOS o `.dmg` deve ser universal (x86_64+arm64) desde já ou só arm64? Isso muda runners, assinatura e gates por formato.]
