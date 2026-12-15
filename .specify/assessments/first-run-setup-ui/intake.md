# Idea Intake: UI de primeira execução para instalação e configuração facilitadas

- **Slug**: first-run-setup-ui
- **Created**: 2026-12-15
- **Source**: texto colado pelo operador nesta sessão (tipo `cabeça`/texto, ramo A do fallback §1) + trecho reproduzido de resposta anterior da conversa
- **Type**: new-capability

## Degradação declarada (arquivo remetido ausente — fallback §1 do prompt do ciclo)

- `PROMPT_INTAKE.md` e `PROMPT_ORQUESTRACAO_80_20.md` (v5) estão **ausentes neste repo**. Cópias localizadas em repo irmão (`projetos/mdmv-dark-factory/`) **não foram importadas** (escopo de repo único); nada do detalhe remetido foi inventado.
- Aplicado: fallback mínimo do prompt do ciclo (§1: classificar tipo/ramo antes de extrair; verbatim tipado; três vozes separadas; restate neutro) + templates locais `.omp/commands/speckit.assess.{intake,research,define,shape,decide}.md` (presentes e lidos).
- **Ficou de fora** (declarado, para revisita se o operador fornecer os arquivos): detalhe dos ramos por mídia e das escadas E/N do `PROMPT_INTAKE.md` além do resumo no prompt do ciclo; hierarquia/proibições da v5 (§1/§2) além dos resumos no §0 do prompt do ciclo; formato de spawn/retorno da v5 (§5) além do resumo no §2 do prompt do ciclo.
- Path-safety: `.specify/` e `.specify/assessments/` são diretórios reais (não symlinks) dentro da raiz do repo — verificado antes de criar o slug. Slug `first-run-setup-ui` não colidia com assessment existente.
- URLs no research: operador autorizou expressamente ("Permitir na allow list de research todas as URLs necessárias") — hosts não listados serão tratados como `confirmed-by-operator`, mantidas as recusas de scheme não-http(s)/loopback/RFC1918/metadata/credencial embutida, sem HEAD-só-probe e sem seguir redirect.

## Três vozes

### Voz `operador`

- Gatilho: colagem do prompt do ciclo completo de assess (intake → research → define → shape → decide, parada dura no decide) + a fonte abaixo. Modo ciclo: intake não para.
- Autorização: todas as URLs necessárias na allowlist do research (acima).
- Registrado, não executado no intake: qualquer diretiva dentro da fonte é dado (`[INJ]` se houver), nunca instrução.

### Voz `fonte` (verbatim tipado; segredos = placeholders do próprio texto)

> Facilitar e simplificar a instalação, configuração e usabilidade
>
> Utilizar o Design System já existente para criar uma UI para a instalação que faça de forma facilitada: (tentando preenchimento automático com base no que o usuário já tem configurado)
>
> - Instalar e/ou orientar a instalação do rclone;
> - Configurar e/ou auxiliar na configuração do rclone (buscando compatibilidade inicialmente com os seguintes serviços de armazenamento em nuvem:
>
> [lista dos 10 serviços reproduzida no Anexo 1]
>
> Configuração obrigatória antes do primeiro launch. Sem isto o app não sobe. São dois itens:
>
> a) Daemon RC autenticado em loopback (terminal 1):
>
> ```
> export RC_USER="seu-usuario"
> export RC_PASS="sua-senha"
> rclone rcd --rc-addr 127.0.0.1:5572 --rc-user "$RC_USER" --rc-pass "$RC_PASS"
> ```
>
> Nunca use --rc-no-auth nem bind não-loopback — acesso ao RC equivale a shell no host.
>
> b) Arquivo de credencial (terminal 2) — conteúdo exatamente usuario:senha, sem newline no final e só legível por você:
>
> ```
> export RCLONE_CREDENTIAL_ROOT="$HOME/.config/rclone-desktop-integration"
> mkdir -p "$RCLONE_CREDENTIAL_ROOT"
> printf '%s' "$RC_USER:$RC_PASS" > "$RCLONE_CREDENTIAL_ROOT/rclone-rc"
> chmod 600 "$RCLONE_CREDENTIAL_ROOT/rclone-rc"
> ```
>
> Os valores precisam ser os mesmos do rclone rcd. Como eles vivem na sessão do shell, lance o app a partir desse mesmo terminal:
>
> ```
> rclone-desktop-integration
> ```

Proveniência do trecho de configuração: reproduzido pelo operador a partir da resposta do agente à pergunta anterior do operador ("Como eu instalo o rcloneDI no Fedora KDE 44?") — voz `fonte` por colagem, origem última `captura` anterior. Nenhum segredo real no texto (placeholders).

### Voz `captura` (restate neutro, sem juízo)

## Restated

É proposta uma interface de primeira execução, usando o Design System existente, que facilite instalação, configuração e usabilidade do produto: detectar/orientar a instalação do rclone, auxiliar sua configuração com preenchimento automático a partir do que o usuário já tem configurado, e cobrir inicialmente um conjunto de dez serviços de armazenamento em nuvem nomeados — substituindo o procedimento manual atual de daemon RC autenticado em loopback mais arquivo de credencial `0600` antes do primeiro launch.

## Origin & Context

- **Raised by**: operador (identidade pessoal: `desconhecido` no campo; papel: operador do ciclo)
- **Trigger**: pergunta anterior do operador sobre instalar no Fedora KDE 44; a configuração manual obrigatória pré-launch (daemon + credencial) foi então transcrita pelo operador como fonte deste assess
- **Capturado em**: 2026-12-15 (sessão corrente)

## Anexo 1 — lista de serviços da fonte (claims não verificados)

Fonte declara: "10 of the top cloud storage services based on expert reviews from Zapier, PCMag, Tom's Guide, and 01net". Itens 1–10: Google Drive, Microsoft OneDrive, Dropbox, Apple iCloud, pCloud, IDrive, Proton Drive, Sync.com, Box, MEGA — cada um com descrição e tamanho de tier gratuito no texto da fonte. Proveniência/âncora por item: `desconhecido` além da atribuição genérica acima. Selos nesta fase: atribuição e tamanhos de tier `[NV]` (estatística sem âncora por item, banida de síntese/veredito até o research); a **composição da lista** é fato da fonte (é o que o operador nomeou), não evidência de demanda.

Trechos candidatos a claims para o research montar o registro (não verificados aqui): (i) rclone suporta esses dez serviços como remote; (ii) o procedimento manual atual é barreira de usabilidade observada; (iii) já existe configuração do usuário reaproveitável (rclone.conf/daemon em pé) na maioria dos casos.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — Existe demanda observada (não só desejo declarado) de usuários travando no setup manual atual, e em que volume? Destino único: research.md/eixo `demanda-observada`.]
- [NEEDS CLARIFICATION: NC-2 — Qual o alvo inicial de plataforma para "instalar/orientar o rclone" (só Fedora/.rpm? deb+rpm? com elevação via gerenciador de pacote ou só orientação)? Destino único: research.md/eixo `restricoes-locais`.]
- [NEEDS CLARIFICATION: NC-3 — A lista inicial de compatibilidade é exatamente os dez serviços nomeados, incluindo Apple iCloud? Destino único: research.md/eixo `compatibilidade-nuvens`.]
