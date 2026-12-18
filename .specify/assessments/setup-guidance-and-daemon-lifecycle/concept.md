# Concept: condução guiada do setup e pergunta de persistência do daemon

- **Slug**: setup-guidance-and-daemon-lifecycle
- **Created**: 2026-12-17
- **Recommended option**: A

## Options

### Option A — Condução honesta + pergunta ao fechar (sem lembrar)

- **Sketch**: quando falta `systemd --user`, o painel explica a causa, deixa de ofertar o botão de subir daemon como se fossa funcionar (ou o desabilita com o motivo), mostra o comando manual em texto copiável e nunca reporta falso sucesso ao parar. No OAuth, cada código de erro apresentado ganha uma linha de "o que aconteceu + o que fazer"; se o browser não abrir, a URL de autorização aparece como texto copiável; porta 53682 ocupada ganha explicação própria; fluxo abandonado ou estourado no tempo limpa a sessão OAuth e o remote parcial. Ao fechar, se o daemon foi subido pelo app nesta sessão, ele pergunta "manter rodando até o logout?" com default "parar"; manter significa que a próxima abertura o adota; nada é lembrado entre fechamentos e a unit nunca é habilitada.
- **Appetite**: small (dias–semanas; budget, não estimativa)
- **Trade-offs**: ganha as duas diretivas do operador com superfície constitucional zero (sem 7ª chave, sem `enable`, sem spawn) e prepara a emenda da spec 010 como pré-condição explícita; sacrifica a conveniência de lembrar a escolha, a cobertura de formulários por provedor e a lista dinâmica de provedores.
- **Rabbit holes**: plumbing do diálogo de fechamento (`CloseRequested` + `prevent_close`) nos dois modos; cleanup do fluxo OAuth na thread bloqueante e no shutdown; testes do crate Tauri fora do `verify.sh`; garantir que "manter" não vire matar/duplicar daemon na abertura seguinte.

### Option B — Condução completa + preferência lembrada + formulários por provedor

- **Sketch**: tudo de A, mais lembrar a escolha de persistência entre sessões, mais formulário dinâmico por provedor (dropdown e parâmetros vindos do próprio rclone), mais pré-condições nomeadas para provedores de credencial.
- **Appetite**: large (budget do assess; meses)
- **Trade-offs**: ganha completude e reduz repetição; sacrifica appetite e exige emenda da constituição VII, fiação do `FileStateStore` (que o app Tauri nem usa), novo estado persistido e muito mais teste; risco alto de virar ciclo de infraestrutura em vez de UX.
- **Rabbit holes**: emenda VII + migração de preferências; modelo de dados por provedor; `config/providers` dinâmico; sessão OAuth singleton com dois fluxos; validação sem login real.

### Option C — Só orientação textual e correções documentais

- **Sketch**: melhora textos de erro e documentação (README stale, cabeçalho da spec, `T008`), sem mudança de comportamento: nada de pergunta ao fechar, nada de cleanup automático, nada de sondar systemd antes do botão.
- **Appetite**: small (horas–dias)
- **Trade-offs**: ganha risco mínimo e corrige confusões documentais; sacrifica a diretiva de persistência, o falso sucesso do stop e a recuperação de OAuth interrompido — conduz apenas parcialmente.
- **Rabbit holes**: nenhum técnico; o risco é parecer que a diretiva foi atendida sem comportamento nenhum.

## Recommendation

**Option A.** É a menor mudança que atende as duas diretivas do operador ("guiar em vez de falhar" e "perguntar ao fechar") sem violar o que está escrito: a pergunta ao fechar exige emenda da spec 010 (FR-004/SC-002), não uma chave nova de preferência; não cria spawn alternativo; não habilita login; e o residual OAuth é exatamente onde o wizard shipped ainda falha "saindo" (códigos crus, URL não copiável, cleanup ausente no timeout). B fica em `DEFER` porque a preferência lembrada depende de emenda constitucional + fiação de um store que o app não usa; C fica `evidence-parcial` porque não responde a diretiva de persistência.

## Out of Scope (for the recommended option)

- `enable`/linger da unit; sobrevivência ao logout.
- Spawn alternativo do daemon sem prova do spike-gate.
- Lembrar a escolha entre sessões (nova chave de `Preference`).
- Formulários dinâmicos por provedor e lista dinâmica de provedores.
- Provar login real de OAuth ou runtime systemd real (seguem `[NV]`, condições de validação).
- Mudar a semântica de adoção por porta.

## Assumptions to Validate

- A spec 010 pode ser emendada para permitir "manter o daemon rodando após fechar, até o logout" com default parar; sem isso, a diretiva vira só texto.
- O diálogo de fechamento cabe nos dois modos (pré-flight e pronto) sem quebrar o hook atual nem os testes que fixam `not_running`.
- `oauthstop` no timeout e no fechamento não interfere num daemon manual/adotado nem num fluxo de outra instância.
- Porta 53682 ocupada é detectável e mapeável a um código fechado sem tentar porta alternativa.
- O crate Tauri continua fora do gate local, então o roteiro de testes do specify precisa incluir os quatro checks manuais.
- Nenhuma escolha do usuário será gravada em `localStorage` (ADR 0008).
