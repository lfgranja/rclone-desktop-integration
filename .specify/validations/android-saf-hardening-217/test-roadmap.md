# Test roadmap — hardening SAF e disponibilidade (ciclo 217)

**Escopo**: fechar os advisories do ACR do #647 no `DocumentIds` (remote `.`/`..`, aliasing de decode, UTF-8 inválido, casos adversariais) e implementar a política pura de `ProviderAvailability` (T036), tudo testável em JVM. O provider Android e o bridge JNI seguem pendentes.
**Autoridade**: assess `.specify/assessments/android-saf-status-mapping/decision.md` (`go`), spec 001 US4/FR-020/021.
**Pré-condições**: toolchain do ciclo 215; `origin/dev = 0992d4c`.

| ID | Passo (ação) | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | 13 testes, 0 falhas | sim |
| S2 | Casos: remote `.`/`..`, `%20` vs `+`, `%FF`, `a|b` cru, `a%00b`, `.`/`..` no path | rejeitados (null) | sim |
| S3 | `ProviderAvailabilityPolicy.evaluate` com/sem provider e remotes | estados corretos; chaves distintas | sim |
| S4 | Job `gradle unit tests` + gate raiz no PR | verdes | sim |

**Evidência**: `.specify/validations/android-saf-hardening-217/evidence.md`.
**Rollback**: reverter o merge; o contrato do #647 permanece.
