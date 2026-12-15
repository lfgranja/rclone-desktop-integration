# Concept: Ajudar no primeiro launch sem assumir o terminal do usuário

- **Slug**: first-run-setup-ui
- **Created**: 2026-12-15
- **Recommended option**: Option A — Detectar e guiar (read-only, inline)

## Options

### Option A — Detectar e guiar (read-only, inline) [menor viável]

- **Sketch**: Ao abrir sem pré-condições satisfeitas, a pessoa vê um painel inline e dispensável (mesmo idioma visual do setup de overlay já embarcado: lista, "Pular", reabrir em Settings) que diagnostica em linguagem simples o que falta — binário rclone ausente, daemon autenticado fora do ar, variável de credencial não exportada no contexto deste launch, arquivo de credencial com permissão errada ou formato inválido — e mostra o comando externo exato para a família dela (`.deb`/`.rpm`), para ela executar no terminal. Se as pré-condições já estão de pé, o painel não bloqueia nada: o app abre como hoje e o Remote Manager atual segue listando os remotes já existentes pelo RC. O painel não escreve credencial, não sobe daemon, não eleva privilégio e não lê o arquivo de configuração do rclone.
- **Appetite**: medium (budget) — o custo dominante não é o painel, é tornar o diagnóstico alcançável num ponto do launch em que hoje o processo morre antes de qualquer janela, sem transformar essa superfície pré-autenticada em porta para comandos privilegiados.
- **Trade-offs**: ganha observabilidade do motivo da falha e um caminho guiado sem nenhuma superfície nova de segredo/execução (F1–F5 do premortem ficam fora por exclusão); sacrifica a comodidade total — os dois terminais manuais continuam existindo, só deixam de ser adivinhação. Depende de sinais de detecção confiáveis nos contextos reais de launch (ícone desktop vs shell).
- **Rabbit holes**: desenhar a superfície pré-flight de modo que ela não herde nenhum comando do app autenticado (F6); detecção de env no contexto de launch gráfico, onde "exportada no meu shell" e "visível para o app" divergem; apresentar diagnóstico de credencial (permissão/newline) sem jamais ecoar conteúdo.

### Option B — Não construir UI: só endurecer a documentação do status quo

- **Sketch**: A experiência continua sendo o procedimento manual de dois terminais; o que muda é a página de troubleshooting do produto passar a nomear explicitamente os modos de falha conhecidos (lançar sem env, credencial com newline criada em editor, permissão/`chmod`, daemon de um terminal aberto contra credencial de outro, launch por ícone sem shell) com a correção de cada um. Nenhum código novo no produto.
- **Appetite**: small (budget).
- **Trade-offs**: custo e risco de produto ~zero, preserva a postura de segurança atual intacta; sacrifica quem não lê README antes de clicar no ícone — exatamente quem o procedimento atual já perde sem deixar rastro.
- **Rabbit holes**: baixo; o risco é de eficácia, não de escopo — sem canal de observação, nem se saberá se a documentação adicional mudou alguma conclusão de first-run.

### Option C — Wizard completo de bootstrap (credencial + daemon + nuvens guiadas)

- **Sketch**: Um assistente de primeiro uso que, dentro do app, gera e grava a credencial do daemon, sobe e supervisiona o processo do rclone, oferece instalar o binário quando ausente e conduz a criação de remotes provedor a provedor com seus fluxos de autorização, a partir do que já existe configurado na máquina.
- **Appetite**: large (budget) — é a soma de quatro subsistemas novos (escrita de segredo, supervisão de processo, elevação/instalação, catálogo OAuth × provedores) sobre uma reestrutura de startup, cada um com regime próprio de falha.
- **Trade-offs**: é a única opção que elimina integralmente as etapas manuais; em troca concentra todos os modos F1–F6 do premortem, exige decisão de propriedade do daemon (filho da GUI vs serviço do usuário vs nunca spawnar — `[NV]`), bate de frente com a constituição VII no auto-fill literal (CL-02) e com o precedente anti-elevação (CL-03), e herda qualificadores por provedor (OAuth nunca RC-only, `client_id` Google aposentando em 2026, iCloud reauth 30d, Proton beta) que nenhum wizard único resolve.
- **Rabbit holes**: ownership/órfão do daemon e senha em ambiente de processo; token OAuth atravessando a UI; escopo de dois provedores nomeados que nem backend têm (IDrive/Sync.com) virando escrita de backend disfarçada de UI; prazo do `client_id` compartilhado do Google.

## Recommendation

Recomendo a **Option A** como teto do que a evidência atual sustenta: ela ataca o problema nomeado (falha silenciosa sem diagnóstico) usando exatamente o padrão que este repo já decidiu e embarcou para "perguntar/detectar na primeira execução" (inline, dispensável, detecta a máquina, nunca eleva), respeita CL-02/CL-03 por exclusão em vez de por exceção, e reaproveita o que já existe pós-daemon (RemoteManager via RC) em vez de reconstruí-lo. A Option B é o piso honesto se nem o custo medium da A se justificar — e é também o destino natural se a pergunta de demanda seguir sem resposta. A Option C não tem nenhuma das suas quatro pernas sustentada por evidência suficiente hoje (demanda `[NV]`, ownership `[NV]`, OAuth upstream `[NV]`, dois provedores sem backend `[EV]`).

## Fora do shape:

- Gerar/escrever credencial RC pelo app; subir, supervisionar ou parar o daemon pelo app.
- Instalar pacotes/binários com qualquer forma de elevação embutida, ou baixar executável em runtime.
- Ler/parsear `rclone.conf` na camada de apresentação; exibir valores de parâmetros/segredos de remotes existentes.
- Fluxo OAuth guiado por provedor e catálogo de provedores (a lista corrigida de 8 com ressalvas é trabalho futuro, não fatia inicial).
- Wizard obrigatório bloqueante, persistência nova de estado em `localStorage`/store escondido, telemetria de funil (métrica de sucesso é pré-condição de leitura, não feature desta fatia).

## Assumptions to Validate

- Existe população real além do operador tropeçando no setup manual — NC-1 segue `[NV]` bloqueante; o specify precisa de um plano de observação (canal legível, leg humana cronometrada) antes de qualquer promessa de volume.
- Há uma forma de superfície pré-flight separada que mostra diagnóstico sem expor comandos do app autenticado e sem afrouxar o fail-closed (premortem F6; `main.rs:38-47` é a âncora).
- Os sinais de detecção (binário, daemon respondendo autenticado, env visível ao processo, arquivo `0600` bem-formado) são confiáveis nos contextos reais de launch Fedora `.rpm` e Debian `.deb` — NC-2 metade-demanda `[NV]`.
- Mostrar o comando externo exato por família é aceito como "guiar" — nenhum precedente mede satisfação disso; validar com a legível tentativa humana, não com probe de container.
