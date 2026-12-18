# Test roadmap — contratos de documento e ponte SAF (ciclo 216)

**Escopo**: fatia fechável de T035: `DocumentIds` (ids estáveis e confinados ao root, sem traversal) e a porta `StatusBridge` (Kotlin), com testes JVM. O `DocumentsProvider` completo e o bridge JNI ficam para o próximo ciclo.
**Autoridade**: assess `.specify/assessments/android-saf-status-mapping/decision.md` (`go`), spec 001 US4/FR-020.
**Pré-condições**: toolchain JDK 21 + Android SDK 35 + Gradle 8.9 (ciclo 215).

| ID | Passo (ação) | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | 9 testes, 0 falhas | sim |
| S2 | Casos de traversal/path absoluto/NUL/remote inválido/percent malformado | rejeitados (exceção ou `null`) | sim |
| S3 | Job `gradle unit tests` no PR | verde | sim |
| S4 | Gate raiz no PR | verde | sim |

**Evidência**: `.specify/validations/android-provider-216/evidence.md`.
**Rollback**: reverter o merge; o scaffold do ciclo 215 permanece.
