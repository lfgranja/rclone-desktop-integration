# Problem — abrir arquivos e obter estado no Android sem mount

## Inputs used

`intake.md`; evidência local do fork/repo; brief de research do data path
(`ses_d7abc051effeDs40z6dHMvEYAP`, 2026-12-17); assess SAF anterior
(`.specify/assessments/android-saf-status-mapping/decision.md`).

## Affected users & stakeholders

- Usuário Android que navega nos remotes pelo seletor de documentos do sistema e quer abrir um
  arquivo já em cache (FR-020) e ver cache/upload (US4).
- Mantenedores: o provider e o núcleo precisam continuar sem duplicar estado operacional e sem
  segredo exposto.
- O `rclone` continua dono de transferência, cache e configuração; o app só apresenta e aciona.

## Evidência do problema

- `[EV]` `openDocument` hoje falha fechado (read-only, sem data plane) em
  `apps/android/provider/.../RcloneDocumentsProvider.kt`.
- `[EV]` o fork não tem endpoint RC de leitura de arquivo; os métodos VFS são 8, nenhum lê bytes
  (`/home/luis/development/rclone/vfs/rc.go`).
- `[EV]` o namespace `operations` registra `operations/getfile` com teto de 2 MiB por chamada
  (offset/count) e não há `operations/cat` no fonte.
- `[EV]` existe `librclone/gomobile` no fork (rclone in-process no Android).
- `[NV · doc]` o provider pode ser iniciado pelo sistema sem a Activity (comportamento documentado do ContentProvider, não exercitado neste host); a porta `StatusSource` é
  assíncrona e o JNI é síncrono (assess SAF, condição nomeada).
- `[NV]` tamanho/RAM do AAR, suporte de Range por backend, comportamento de clientes de mídia,
  inicialização do núcleo sem Activity.

## Goals

1. Escolher o mecanismo de bytes do `openDocument` que não exija mount nativo, root ou daemon
   externo obrigatório, e que seja verificável em emulador.
2. Escolher a arquitetura da ponte de estado que funcione quando o provider começa sem Activity.
3. Deixar explícito o que é `[NV]` e como cada item será provado.

## Non-Goals

- Implementar o provider/ponte neste ciclo (o assess para no decide).
- Mount nativo, root, escrita, sincronização entre dispositivos.
- Substituir o rclone ou o modelo de estado do produto.

## Success metrics

- `openDocument` serve um arquivo em cache no emulador sem listener de rede obrigatório, sem
  mount e sem root.
- Estado canônico disponível no provider iniciado headless, com o mesmo `StatusSource`.
- Nenhum segredo em log/erro; nenhuma duplicação de estado operacional.

## Cost of inaction

FR-020 incompleta; P4 fica só na casca de navegação; o provider nunca abre arquivo de verdade e a
ponte de estado morre quando a Activity não está viva.

## Restrições nomeadas

Constituição e invariantes do `OBJETIVO.md` (sem mount/root, um `StatusSource`, sem estado
duplicado, segredo nunca exposto); SAF `MANIFEST`/`MANAGE_DOCUMENTS`; `minSdk 26`.

## Pronto parece

No emulador: seletor SAF lista remote, abre um arquivo em cache, mostra o estado e o percentual;
o provider iniciado sem a Activity ainda mostra estado; nada abre porta pública, monta ou pede root.
