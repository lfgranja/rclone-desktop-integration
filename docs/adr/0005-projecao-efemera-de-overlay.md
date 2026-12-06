# ADR 0005 — Projeção efêmera de overlay

## Contexto

A constituição (princípio VII) e a ADR 0002 estabelecem que o estado operacional pertence ao rclone e que o cliente persiste somente `Preference` (6 chaves, `0o600`). A story P2 exige apresentar o mesmo estado canônico dentro do gerenciador de arquivos (FR-005), sem consulta síncrona por pintura (FR-004) e sem que nenhuma extensão fale com o RC (FR-001).

As frentes do assess de overlays (PR #274) mostraram que todo precedente bem-sucedido (Nextcloud, Dropbox, Seafile) usa uma projeção do estado, pré-computada pelo processo dono da consulta, lida em O(1) pela extensão fina do shell. Sem uma projeção, restariam apenas duas alternativas incompatíveis com os invariantes: a extensão consultar o RC (duplica parse/auth/segredo em N processos) ou daemon permanente novo (muda o produto). Este ADR registra a exceção controlada que torna a projeção legítima.

## Decisão

1. **Projeção derivada, efêmera e descartável.** O processo do app pode manter, **em memória** e publicar em arquivo runtime, uma projeção derivada dos `PathStatus` já obtidos pela fonte única (`StatusSource`): mapa `path → badge`, com `generation` monotônica e `observed_at` da borda. A projeção **não é** estado operacional: é cache reconstruível a cada ciclo de poll, sem valor fora do TTL, e é apagada/expirada sem deixar resíduo.
2. **Fora do `Preference` e fora do mount.** O arquivo vive sob o diretório runtime do usuário (`$XDG_RUNTIME_DIR/<app>/` no Linux; container do App Group no macOS futuro), com diretório `0o700` e arquivo `0o600`, escrita atômica (tmp+rename via `SecureFileCreator`). Nunca dentro da raiz montada pelo rclone. Nenhuma chave nova entra no `Preference`; `StateStore` continua gravando só as 6 chaves atuais.
3. **TTL curto e renovação por snapshot completo.** Cada publicação bem-sucedida escreve o snapshot completo retido com `expiresAtMs = generatedAtMs + 5_000` (≥2 ciclos do poll de 2 s). Diffs por geração servem só para invalidação/repintura nos shells. Path ausente do ciclo corrente (ou `Unmanaged`/`stale`/futuro) é evictado do mapa retido na publicação seguinte.
4. **Conteúdo mínimo e sem segredo.** Schema versionado com `schemaVersion`, `generatedAtMs`, `expiresAtMs`, `generation`, `roots[]` e `entries[]` (`path`, `badge`, `state`, `generation`). Sem credencial, remote, endpoint, config ou percentual no piloto. O agregado de pasta é calculado na ingestão e incluído como entrada própria.
5. **Leitura = NOP quando vencida.** Extensão (e o oráculo de diagnóstico) tratam arquivo ausente, expirado, de geração regressiva ou fora dos `roots` como **sem emblema**. Estado antigo nunca é apresentado como atual — mesma regra de `PathStatus::current_state_as_of`.
6. **Sem daemon.** A projeção só existe enquanto o app publica; fechado o app, o TTL neutraliza o arquivo em ≤5 s. Um serviço residente “só para badge” exigiria nova ADR.

## Consequências

**Positivas**

- Extensões de shell ficam O(1), burras e sem segredo; toda a inteligência (classificação, frescor, agregação) fica no processo que já consulta a fonte.
- Nenhuma consulta nova ao RC nasce de overlay: a projeção consome o poll existente (FR-001/FR-004/FR-006 preservados por construção).
- O custo de trocar de transporte (arquivo → socket) fica confinado ao publicador, sem tocar domínio nem contrato com os shells.

**Negativas / custos aceitos**

- Existe um segundo artefato local (derivado) além do `Preference`; ele é governado por esta ADR (TTL, permissão, localização, schema) e por testes que provam atomicidade, `0600`, evicção e ausência de segredo.
- Sem app em execução não há projeção vigente: overlays “sempre presentes” estilo Dropbox/Nextcloud ficam fora até que o produto ganhe vida residente por outra razão (decisão separada).
- O vocabulário visual do piloto (6 famílias) é menor que os 10 estados canônicos; a verdade completa continua no painel.

## Alternativas rejeitadas

- **Extensão consultando o RC diretamente:** viola fonte única e espalha credencial/parse por N processos de shell.
- **Helper CLI por arquivo:** spawn síncrono na thread de pintura do gerenciador (anti-padrão documentado do Insync).
- **Persistir a projeção como `Preference`/banco local:** criaria segunda fonte de verdade sujeita a stale permanente; rejeitado pela ADR 0002 e pela constituição VII.
- **Daemon permanente dedicado:** novo ciclo de vida, updates e superfície de ataque desproporcionais ao ganho neste estágio (`DEFER` no assess).

## Evidência

- `[EV]` Assess `.specify/assessments/overlay-integrations/` (PR #274): `research.md` §§1–2 (baseline local e padrões de precedentes), `shape.md` (opções E/F e invariantes da projeção), `decide.md` (veredito restrito ao spike + publicador).
- `[EV]` Código: `OverlayDecisionService` já filtra stale/futuro/`Unmanaged` e emite por geração (`libs/domain/src/service/overlay_decision.rs`); `SecureFileCreator` já escreve atômico `0o600`/`0o700` (`libs/infra/src/storage/secure_file.rs`).
- `[NV]` Transporte arquivo+watcher sob o Dolphin real, packaging per-user e coexistência com `dolphin-plugins`: gates do spike (probe `scripts/ci/dolphin_overlay_probe.sh`), não afirmados por esta ADR.

## Data/Status

**Data:** 2026-12-06 · **Status:** Aceita (escopo: substrato de projeção do spike de overlay; nenhum shell é dado por suportado por esta ADR)
