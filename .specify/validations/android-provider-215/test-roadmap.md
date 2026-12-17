# Test roadmap — scaffold Android provider (ciclo 215)

**Escopo**: fundação Gradle/Kotlin do provider SAF (T033/T035) com o mapper de estado espelhando o contrato Rust (ciclo 214) e um job de CI Android. Sem device; sem emblema/GUI.
**Autoridade**: assess `.specify/assessments/android-saf-status-mapping/decision.md` (`go`), spec 001 US4/FR-020/021.
**Pré-condições**: toolchain local (JDK 21 + Android SDK 35 + Gradle 8.9).

| ID | Passo (ação) | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | 5 testes, 0 falhas | sim |
| S2 | Mesmo teste com percentual inválido/chave desconhecida | normaliza/falha fechado | sim |
| S3 | `.github/workflows/android.yml` no PR | job `gradle unit tests` verde | sim |
| S4 | Gate raiz `verify.sh` no PR | verde | sim |

**Evidência**: `.specify/validations/android-provider-215/evidence.md`.
**Rollback**: reverter o merge; nada no gate raiz muda.
