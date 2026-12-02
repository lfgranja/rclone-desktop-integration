import type { PanelState } from "../stores/status.svelte";

export type StateTone =
  | "success"
  | "info"
  | "warning"
  | "accent"
  | "brand"
  | "danger"
  | "neutral"
  | "ai";

export interface StateMeta {
  /** Canonical API label; tests and IPC use it verbatim. */
  readonly label: PanelState;
  /** Human-facing Portuguese label. */
  readonly title: string;
  /** One-line explanation used in rows and the living style guide. */
  readonly description: string;
  readonly tone: StateTone;
  readonly icon: string;
  /** Stable order for the spectrum and legends. */
  readonly order: number;
}

export const STATE_ORDER: readonly PanelState[] = [
  "LocalAvailable",
  "Uploading",
  "PendingUpload",
  "Partial",
  "RemoteOnly",
  "Error",
  "Disconnected",
  "Unavailable",
  "CacheRestarting",
  "Unmanaged",
];

export const STATE_META: Record<PanelState, StateMeta> = {
  LocalAvailable: {
    label: "LocalAvailable",
    title: "Disponível localmente",
    description: "Arquivo completo no cache local.",
    tone: "success",
    icon: "check",
    order: 0,
  },
  Uploading: {
    label: "Uploading",
    title: "Enviando",
    description: "Transferência em andamento para o remote.",
    tone: "brand",
    icon: "upload",
    order: 1,
  },
  PendingUpload: {
    label: "PendingUpload",
    title: "Aguardando upload",
    description: "Alteração local na fila de envio.",
    tone: "accent",
    icon: "clock",
    order: 2,
  },
  Partial: {
    label: "Partial",
    title: "Cache parcial",
    description: "Somente parte do arquivo está local.",
    tone: "warning",
    icon: "layers",
    order: 3,
  },
  RemoteOnly: {
    label: "RemoteOnly",
    title: "Somente no remoto",
    description: "O arquivo existe apenas no remote.",
    tone: "info",
    icon: "cloud",
    order: 4,
  },
  Error: {
    label: "Error",
    title: "Erro",
    description: "A última operação falhou.",
    tone: "danger",
    icon: "alert",
    order: 5,
  },
  Disconnected: {
    label: "Disconnected",
    title: "Desconectado",
    description: "O remote não está acessível.",
    tone: "danger",
    icon: "cloud-off",
    order: 6,
  },
  Unavailable: {
    label: "Unavailable",
    title: "Indisponível",
    description: "Sem observação atual; tentaremos de novo.",
    tone: "neutral",
    icon: "info",
    order: 7,
  },
  CacheRestarting: {
    label: "CacheRestarting",
    title: "Reiniciando cache",
    description: "O cache está sendo reconstruído.",
    tone: "ai",
    icon: "restart",
    order: 8,
  },
  Unmanaged: {
    label: "Unmanaged",
    title: "Não gerenciado",
    description: "Fora dos mounts configurados.",
    tone: "neutral",
    icon: "unmanaged",
    order: 9,
  },
};

export function stateMeta(state: PanelState): StateMeta {
  return STATE_META[state];
}
