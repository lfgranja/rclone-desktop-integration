import { WIZARD_ERROR_CODES } from '../api/remotes';

export type WizardErrorCode = (typeof WIZARD_ERROR_CODES)[number];

/**
 * Closed guidance map (spec 011 FR-004): one plain-language line per OAuth
 * wizard failure code. `satisfies` keeps it exhaustive over the closed
 * vocabulary while the exported view stays indexable by a raw bridge
 * string; `oauth_guidance.spec.ts` guards drift.
 */
const GUIDANCE = {
  already_running: 'já existe uma autorização em andamento',
  not_running: 'nenhuma autorização está em andamento',
  unsupported_step:
    'este provedor pediu um passo que o wizard não sabe responder — use o fallback manual',
  auth_url_unavailable: 'o daemon não expôs uma URL de autorização utilizável',
  oauth_port_unavailable:
    'a porta 53682 está ocupada ou bloqueada — libere a porta/firewall ou use o fallback manual',
  transport: 'o daemon não respondeu de forma utilizável',
  failed: 'a autorização falhou no provedor',
  name_exists: 'já existe um remote com este nome',
} satisfies Record<WizardErrorCode, string>;

export const OAUTH_ERROR_TEXT: Readonly<Record<string, string>> = GUIDANCE;

/**
 * Codes from the "open authorization URL" action that are not wizard
 * status codes (the action has its own closed vocabulary).
 */
const OPEN_ACTION_GUIDANCE: Readonly<Record<string, string>> = {
  open_failed: 'o navegador não abriu — copie a URL de autorização e abra manualmente',
  invalid_url: 'a URL de autorização é inválida',
};

/** Human guidance for any OAuth-related code, falling back to the code. */
export function oauthErrorText(code: string): string {
  return OAUTH_ERROR_TEXT[code] ?? OPEN_ACTION_GUIDANCE[code] ?? code;
}
