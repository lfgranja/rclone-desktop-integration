# Test roadmap — AAR multi-ABI (ciclo 227)

**Escopo**: trocar o AAR x86_64-only pelo AAR arm64+x86_64 publicado, para que devices reais arm64 carreguem o engine Go. Sem mudança de código.

| ID | Passo | Esperado | Automatizável? |
|---|---|---|---|
| S1 | `./gradlew :provider:testDebugUnitTest` | 44 testes, 0 falhas; AAR novo baixado e hash conferido | sim |
| S2 | `unzip -l` do AAR | `jni/arm64-v8a/libgojni.so` e `jni/x86_64/libgojni.so` | sim |
| S3 | CI Android + gate raiz | verdes | sim |

**Rollback**: reverter o merge (volta ao AAR x86_64).
