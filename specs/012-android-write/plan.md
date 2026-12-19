# Implementation Plan: Android write path no provider SAF

**Branch**: `feature/012-android-write` · **Spec**: `specs/012-android-write/spec.md` · **Assess**: `.specify/assessments/android-write/decision.md` · **Status**: plano rascunho (implementação não iniciada)

## Summary

Adicionar escrita ao provider SAF Android: metadados (`createDocument`, `deleteDocument`, `renameDocument`, `isChildDocument`) por operações RC do engine in-process; conteúdo (`openDocument "w"`) por staging privado com upload no fechamento, fail-closed; colunas de estado alimentadas pela escrita em voo (nunca pelo status VFS por arquivo, decisão C3 preservada).

## Technical Context

- **Linguagem/versão**: Kotlin 2.0.21 / Java 17 (provider; `compileSdk 35`, `minSdk 26`).
- **Dependências**: Android SAF (`DocumentsProvider`), engine Go via AAR gomobile pinado (`062f981a…`), `GomobileRpc.call(method, params)`.
- **Armazenamento**: diretório privado do app para staging; nenhum banco nem estado operacional próprio.
- **Testes**: JVM/Robolectric no CI (`:provider:testDebugUnitTest`) + instrumentados no device (`connectedDebugAndroidTest -PtargetAbi=arm64-v8a`).
- **Plataforma-alvo**: Android (o desktop não muda).
- **Metas de performance**: escrita por documento sem bloquear a thread principal; sem varredura por arquivo.
- **Restrições**: ids endurecidos (mesma validação da leitura), fail-closed, zero credenciais no provider, nenhuma permissão nova.
- **Escala**: um documento por operação; sem paralelismo entre documentos.

## Constitution Check

- Trabalho determinístico primeiro: testes antes da implementação (EXPECT RED por tarefa).
- Fail-closed e ausência de segredos: invariantes da casa respeitadas por desenho (staging + upload via engine).
- Evidência `[EV]/[NV]`: a superfície de escrita do AAR é `[NV]` até o probe (condição 1 do `go`); nunca promovida por inferência.
- Sem mudança no domínio Rust; o contrato `libs/domain/src/android.rs` já cobre as colunas de status.

## Project Structure

### Documentation (this feature)

```text
specs/012-android-write/
  spec.md
  plan.md
  tasks.md
  checklists/requirements-quality.md
```

### Source Code (repository root)

```text
apps/android/provider/src/main/kotlin/io/mmdv/rclone/
  RcloneDocumentsProvider.kt   # novos overrides SAF
  WriteBridge.kt               # porta de escrita (interface)
  StagedWrite.kt               # escrita em andamento (staging + job)
  GomobileWriteBridge.kt       # implementação sobre GomobileRpc
apps/android/provider/src/test/kotlin/io/mmdv/rclone/
  WriteBridgeTest.kt
  StagedWriteTest.kt
  RcloneDocumentsProviderTest.kt   # casos de escrita
apps/android/provider/src/androidTest/kotlin/io/mmdv/rclone/
  RcloneDocumentsProviderInstrumentedTest.kt
```

## Complexity Tracking

Nenhuma violação de constituição. Sem dependência externa nova (o engine e o SAF já estão no projeto).

## Resoluções da implementação (2026-12-19, PR #707)

`converge.md` da 012 exige atualização do baseline do gate `converge-append-only` (docs/governance, decisão do SWE); por ora as resoluções ficam aqui:

- **FR-006 (overwrite/conflict)**: last-write-wins por documento, serializado (uma escrita por documento por vez). Sem merge de conteúdo nem versionamento.
- **FR-002 (delete de diretório)**: `operations/rmdir` apenas; diretório não vazio é recusado, nunca cascata.
- **FR-003 (rename de diretório)**: não suportado na v1 (`operations/movefile` é file-only); a flag não é anunciada e o rename de diretório falha fechado.
- **FR-007 (erro após fechar o FD)**: limitação registrada — falha de upload após o close não é reportável ao cliente SAF; staging é descartado e o destino fica intacto.
- **FR-008 / US3 cenário 1**: durante a escrita o documento reporta `pending_upload` sem percentual (total desconhecido); percentual só quando o engine informar um total real.
- **FD fechado sem bytes**: contagem de bytes copiados; zero ⇒ `cancel()`, nunca trunca o destino (`createDocument` de arquivo vazio é upload intencional).
- **Cancelamento**: `CancellationSignal` cancela a sessão e fecha a leitura; conteúdo parcial não é commitado quando o sinal dispara. Um cliente que fecha o FD no meio sem sinal ainda commita o que chegou (limitação do contrato SAF), e resta uma corrida check-then-act entre cancel e commit (baixa).
- **Limitações de arquitetura**: FD de escrita é pipe não-seekable (sem seek/ftruncate); `createDocument` bloqueia a thread do binder durante o upload; `canWrite()` é do provider inteiro (remote somente-leitura anuncia e falha honestamente).

