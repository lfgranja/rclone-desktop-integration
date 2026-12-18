import { ERROR_ACTION_CODES } from '../api/setup';

export type SetupErrorCode = (typeof ERROR_ACTION_CODES)[number];

/**
 * Closed guidance map (spec 011 FR-004): one plain-language sentence per
 * error code the setup bridge can return. `satisfies` keeps it exhaustive
 * over the closed vocabulary while the exported view stays indexable by a
 * raw bridge string; `guidance.spec.ts` guards drift.
 */
const GUIDANCE = {
  no_root: 'nenhuma raiz de credencial pôde ser resolvida',
  already_exists: 'a credencial já existe e não será sobrescrita',
  io_failed: 'o app não conseguiu escrever no disco',
  download_failed: 'a rede não entregou o download pinado',
  checksum_mismatch: 'o download não bateu com o checksum pinado — nada foi instalado',
  extract_failed: 'o arquivo baixado não pôde ser extraído',
  unsupported_arch: 'não há binário pinado para esta arquitetura',
  binary_missing: 'o rclone ainda não está instalado',
  not_running: 'nada que o app tenha subido está rodando',
  credential_unavailable: 'a credencial válida ainda não existe',
  endpoint_invalid: 'o endpoint do RC é inválido',
  systemd_unavailable:
    'o systemd de usuário não está acessível nesta máquina — use o comando manual mostrado ao lado',
  unit_write_failed: 'a unidade do daemon não pôde ser escrita',
  start_failed: 'o daemon supervisionado não subiu',
  stop_failed: 'o daemon supervisionado não parou',
  invalid_url: 'a URL de autorização do OAuth é inválida',
  open_failed: 'o navegador não abriu — copie a URL de autorização e abra manualmente',
} satisfies Record<SetupErrorCode, string>;

export const ACTION_ERROR_TEXT: Readonly<Record<string, string>> = GUIDANCE;
