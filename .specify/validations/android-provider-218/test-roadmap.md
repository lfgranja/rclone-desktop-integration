# Test roadmap — DocumentsProvider real (ciclo 218)

**Escopo**: `RcloneDocumentsProvider` read-only (roots por remote, documento, filhos, `openDocument` fail-closed), contrato de filhos na `StatusBridge` e camada pura `DocumentEntries` testada em JVM. Bridge JNI e e2e em emulador seguem pendentes.
**Autoridade**: assess `.specify/assessments/android-saf-status-mapping/decision.md` (`go`), spec 001 US4/FR-020/021.

| ID | Passo (ação) | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | 17 testes, 0 falhas | sim |
| S2 | Provider compila e manifest declara `MANAGE_DOCUMENTS` + `DOCUMENTS_PROVIDER` | compilação verde | sim |
| S3 | Job Android + gate raiz no PR | verdes | sim |

**Evidência**: `.specify/validations/android-provider-218/evidence.md`.
**Rollback**: reverter o merge.
