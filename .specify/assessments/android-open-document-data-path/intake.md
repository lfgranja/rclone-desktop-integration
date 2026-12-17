# Intake — data path do openDocument e ponte de status Android

- **Data**: 2026-12-17
- **Slug**: `android-open-document-data-path`
- **Fontes**: minha proposta de próximos passos (relatório do ciclo 220), mensagem do operador
  (pede assess completo com pesquisa ampla e veredito final, sem parar em
  `needs-clarification`) e o prompt de assess v1.3 colado (captura).

## Três vozes

- **Fonte (o que o material diz)**: dois itens em aberto — (1) `openDocument` real: como o
  provider Android obtém bytes do rclone sem mount nativo; (2) ponte JNI com inicialização
  headless quando o provider é iniciado sem a Activity do Tauri. O prompt de assess v1.3 define
  o funil intake → research → define → shape → decide e exige veredito `go|defer|kill`.
- **Operador (o que o SWE pediu)**: "aprimore e complemente"; não aceitar
  `needs-clarification` como veredito; usar pesquisa em várias línguas e subagentes; permitir as
  URLs de pesquisa necessárias; decidir com motivos.
- **Captura (estado do material)**: o texto do prompt colado está **truncado** no fim
  (termina em "Exit por NC bloqueante: NC"); dos arquivos remetidos, `.omp/commands/speckit.assess.*.md` existem no repositório,
  mas `PROMPT_INTAKE.md` não existe.

## Restate neutro

Decidir como o provider Android entrega o conteúdo de um arquivo ao cliente SAF e como obtém o
estado do núcleo quando é iniciado sem a interface, preservando as invariantes do produto (sem
mount nativo, sem root, sem duplicar estado, sem expor segredo).

## Desvios declarados

- `Desvios:` o prompt v1.3 chegou truncado; a cauda (regras de saída por NC bloqueante) fica de
  fora e é declarada aqui em vez de inventada. Uso a estrutura do próprio repo
  (`.specify/assessments/`) e os checklists que consegui ler.
- `Desvios:` sem `PROMPT_INTAKE.md` local, aplico o fallback mínimo: classificar a fonte antes de
  extrair, verbatim tipado, três vozes separadas, restate neutro.

## NCs nomeadas

- **NC-1**: qual mecanismo entrega bytes ao `openDocument` (librclone in-process, RC/`getfile`,
  `serve http`, cache do VFS, ou nada agora)?
- **NC-2**: qual arquitetura de ponte de estado sobrevive ao início do provider sem Activity
  (JNI headless, serviço vinculado, socket, ou librclone/Go)?
- **NC-3**: quais riscos de segurança/legal/portabilidade restringem a escolha (loopback
  compartilhado no Android, credenciais, licença Go/AAR, tamanho do APK)?
- **NC-4**: o veredito final por item e o escopo do `go` (integral, pleno, parcial, estreito,
  condicional), `defer` com gatilho ou `kill` tipado.
