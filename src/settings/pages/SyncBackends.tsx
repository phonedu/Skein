// Every backend this library writes to: which one is active, where each
// points, and the last run that backend saw on this device.
import type { Strings } from "../../i18n/strings";
import type { SyncBackend, SyncStatus } from "../../platform/ipc-sync";
import { SettingsGroup } from "./SettingsGroup";
import {
  connectionTypeLabel,
  connectionWhere,
  syncStatusText,
} from "./sync-page-model";

export interface SyncBackendsProps {
  t: Strings;
  backends: SyncBackend[];
  formatTime: (value: string | number) => string;
}

const CONFIGURED: SyncStatus = { configured: true };

export function SyncBackends({ t, backends, formatTime }: SyncBackendsProps) {
  return (
    <SettingsGroup title={t.syncBackendsTitle} className="sync-page">
      <p className="tx-list-note">{t.syncBackendsNote}</p>
      {backends.map((backend) => {
        const last = backend.last ?? null;
        const state = last?.error ? "error" : last?.result ? "ok" : "idle";
        const status = syncStatusText(t, CONFIGURED, last);
        const statusText = last?.at
          ? `${status} · ${formatTime(last.at)}`
          : status;
        return (
          <div
            className="sync-list-row"
            key={backend.connectionId}
            aria-current={backend.active || undefined}
          >
            <span className="sync-vault-text">
              <span className="sync-conn-name">
                <span className="sync-badge">
                  {connectionTypeLabel(t, {
                    id: backend.connectionId,
                    provider: backend.provider,
                    endpoint: backend.endpoint,
                    s3Flavor: backend.s3Flavor,
                  })}
                </span>
                <span>{connectionWhere(backend)}</span>
              </span>
              <span className="sync-last">
                {t.syncPrefixLabel} {backend.prefix || "/"} ·{" "}
                {backend.encrypted ? t.syncEncrypted : t.syncNotEncrypted}
              </span>
              <span className="sync-vault-status" data-state={state}>
                <span className="sync-vault-dot" aria-hidden />
                {statusText}
              </span>
            </span>
            {backend.active && (
              <span
                className="sync-check-mark"
                aria-label={t.syncBackendActive}
              >
                ✓
              </span>
            )}
          </div>
        );
      })}
    </SettingsGroup>
  );
}
