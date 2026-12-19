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
