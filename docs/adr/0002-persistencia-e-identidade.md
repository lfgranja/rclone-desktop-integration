# ADR 0002 — Persistência e identidade

## Contexto

A stack MDMV define "Postgres for everything" como eixo de persistência (§4) e Zitadel como IdP OIDC padrão (§6), sempre atrás de traits de domínio e adaptadores. A mesma seção §4, porém, estabelece duas ressalvas decisivas: SQLite foi removido do padrão e "necessidade real de operação offline decide-se por ADR de projeto — nunca por padrão"; e o acesso é exclusivamente via `sqlx`, sem ORM.

Este satélite é um **cliente**: GUI desktop/mobile mais integrações com o gerenciador de arquivos. Não há componente servidor próprio neste projeto (`[EV]` ausência de serviço/API própria nos artefatos locais; `[INF]` escopo descrito no briefing). O estado operacional que o usuário vê — remotes, cache VFS, uploads pendentes, jobs — já pertence ao rclone e é exposto pelo arquivo de configuração e pela API RC. Criar um banco local significaria duplicar essa fonte da verdade e manter infraestrutura de servidor em cada dispositivo, sem ganho funcional, contrariando YAGNI/KISS (§1 da stack).

A API RC exige cuidado: o acesso a ela equivale a acesso de shell ao usuário que executa o rclone, o bind padrão é loopback (`localhost:5572`) e `--rc-no-auth` não deve ser usado fora de loopback. Ao mesmo tempo, a GUI precisa persistir um pequeno conjunto de preferências locais (tema, caminho de configuração do rclone, preferências de exibição de overlay, último remote selecionado) e a autenticação do RC deve ser configurável sem acoplar o domínio a detalhes do rclone.

## Decisão

1. **Postgres é canônico apenas em componentes servidor.** Se algum dia existir um serviço MDMV de gerenciamento remoto, ele usa PostgreSQL com `sqlx`, migrations versionadas e nenhum ORM, atrás de traits de repositório no domínio. Nenhum Postgres local é exigido em desktop/mobile, e nenhum SQLite é introduzido por conveniência. Esta ADR não revoga a norma: exerce a cláusula de decisão por projeto da §4 e delimita o que conta como "estado de aplicação" neste cliente — preferências locais, não o estado do rclone.

2. **`StateStore` como trait no domínio.** A interface de persistência de preferências/estado local é definida em `libs/domain/`, sem conhecer formato de arquivo, caminhos, bibliotecas ou o rclone. O adaptador concreto em `libs/infra/` persiste em arquivo de preferências local com **permissão `0o600`**, escrita via `SecureFileCreator` (nunca `std::fs::write()` direto), validação de caminho via `PathValidator`, escrita atômica e nenhum segredo ou dado sensível em erro/log. Futuro armazenamento (inclusive Postgres em servidor) será outro adaptador da mesma porta.

3. **rclone config + RC são a fonte da verdade operacional.** Adaptadores `RcloneConfig` e `RcClient` expõem remotes, status de cache/upload e jobs ao domínio via portas. O `StateStore` não duplica, não sincroniza e não interpreta esse estado; ele guarda apenas preferências da GUI e a configuração de conexão necessária ao adaptador RC.

4. **Autenticação RC local via adaptador.** O adaptador mantém bind em loopback, usa `--rc-user`/`--rc-pass` ou `--rc-htpasswd`, aplica TLS quando a porta for alcançável por terceiros e **nunca** usa `--rc-no-auth` fora de loopback. Credenciais ficam no arquivo de preferências com `0o600` (ou `.tokens/` com `0o600`, conforme §6 da stack), carregadas pelo adaptador, nunca pelo domínio.

5. **Zitadel somente se houver gerenciamento remoto.** Hoje não há backend, login de usuário nem operação multi-usuário no cliente: **YAGNI** — não introduzir IdP, OIDC, fluxo de login, banco ou sync entre dispositivos. Se o gerenciamento remoto surgir, será objeto de nova ADR, com Zitadel atrás de trait de identidade e Postgres no serviço.

## Consequências

**Positivas**

- Cliente sem dependência de servidor de banco: instalação leve, sem portas de banco expostas e sem migrações no dispositivo do usuário.
- Uma única fonte da verdade para o estado operacional (o próprio rclone), evitando divergência entre banco local e cache/remotes reais.
- Superfície de ataque reduzida: RC protegido por loopback + autenticação, segredos em arquivo `0o600`, domínio sem segredos.
- Substituibilidade: trocar o adaptador de preferências ou de RC não altera lógica de negócio (princípio VI da constituição).

**Negativas / custos aceitos**

- Sem histórico consultável, agregação ou analytics no cliente; isso é deliberado e pertence ao eventual serviço.
- Preferências não sincronizam entre dispositivos (aceito; sync exigiria backend e seria YAGNI hoje).
- O adaptador de config do rclone deve tolerar mudanças de formato entre versões do rclone; o isolamento da porta limita o impacto.
- Se o gerenciamento remoto aparecer, será necessária nova ADR e um serviço com Postgres + Zitadel — custo adiado conscientemente, não oculto.

**Neutras**

- O padrão MDMV (Postgres canônico, Zitadel) permanece intacto para componentes servidor; a decisão aqui é de escopo, não de revogação.

## Alternativas rejeitadas

- **Postgres local/embarcado em cada desktop/mobile:** custo de instalação, migrações, backup e portas sem necessidade; duplicaria a fonte da verdade do rclone e violaria YAGNI/KISS.
- **SQLite local:** removido do padrão pela §4; não há necessidade offline provada além de preferências simples, e a própria stack exige ADR de projeto para reintroduzi-lo (esta ADR não o reintroduz).
- **ORM (SeaORM, Diesel ou equivalente):** proibido pela stack; todo acesso a Postgres, quando houver servidor, será `sqlx` com SQL explícito.
- **Zitadel/OIDC no cliente local:** sem gerenciamento remoto, adicionaria dependência de rede, sessão e superfície de ataque; a autenticação relevante hoje é a do RC local.
- **Expor o RC sem autenticação ou fora de loopback:** equivaleria a conceder acesso de shell ao processo rclone; rejeitado por segurança.
- **Fazer o `StateStore` espelhar o estado do rclone:** risco de divergência e stale data; o estado permanece no rclone.

## Evidência

- `[EV]` Leitura local de `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` (19/11/2026): §1 (YAGNI/KISS e adaptadores), §4 (Postgres canônico, `sqlx` sem ORM, SQLite removido com decisão por ADR), §6 (Zitadel, `SecureFileCreator`, `PathValidator`, `0o600`/`0o700`, segredos em `.tokens/`).
- `[EV]` `curl -LsS https://rclone.org/rc/#security` (via `https://rclone.org/rc/`) → "Access to the rc API is equivalent to shell access as the user running rclone"; "The default bind is loopback ( localhost:5572 ); keep it there"; "Do not use --rc-no-auth on a non-loopback bind"; usar `--rc-user`/`--rc-pass` ou `--rc-htpasswd`, mais TLS, quando a porta for alcançável por terceiros.
- `[EV]` Leitura local de `.specify/memory/constitution.md` v1.2.0 — princípio VI (acoplamento por adaptador/roteador) e Project Scope Note (stack normativa do satélite).
- `[EV]` `README.md` do spike `rclone-desktop-integration-egui`: "A API RC do rclone equivale a acesso de shell ao usuário que roda o processo... Mantenha o bind em loopback e use autenticação quando aplicável. Este spike não armazena credenciais."
- `[INF]` Ausência de componente servidor e de requisito de sync entre dispositivos, inferida do escopo de cliente GUI e da ausência de serviço nos artefatos locais.
- `[NV]` Contrato upstream de status por arquivo (https://github.com/rclone/rclone/issues/8779) ainda em discussão; não altera esta decisão, mas reforça que o estado vem do rclone e pode mudar de vocabulário.

## Data/Status

**Data:** 2026-11-28 · **Status:** Aceita
