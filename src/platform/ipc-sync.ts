// The built-in sync's commands. Settings keeps the connection per folder and
// the backend stores the secrets apart from it; these wrappers only move JSON.

import { commands } from "./bindings/files";

export interface SyncConfig {
  /** The connection this vault binds to; empty or "new" makes one. */
  connectionId?: string;
  provider: "webdav" | "s3";
  endpoint: string;
  bucket: string;
  prefix: string;
  region: string;
  pathStyle: boolean;
  /** `standard` uses If-None-Match, `oss` its own header, `kodo` a native upload token. */
  s3Flavor?: "standard" | "oss" | "kodo";
  keepDays: number;
  /** Whether this device chose keepDays; only then does it replace the folder's. */
  keepChosen?: boolean;
  /** Whether this vault's repository is end-to-end encrypted. */
  encrypted?: boolean;
  /** Local vault identity; the encryption password is keyed by it. */
  vaultId?: string;
}

export interface SyncCredentials {
  username: string;
  password: string;
  accessKey: string;
  secretKey: string;
  /** Per-vault encryption password; never a connection credential. */
  syncPassword?: string;
}

interface SyncResult {
  revision: string;
  uploaded: number;
  downloaded: number;
  removed: number;
  moved: number;
  conflicts: string[];
  deferred: string[];
  unchanged: number;
  identityReassigned?: string[];
  failed?: string[];
}

export interface SyncLast {
  at: string;
  result?: SyncResult | null;
  error?: string | null;
}

export interface SyncConnection {
  id: string;
  provider: "webdav" | "s3";
  endpoint: string;
  bucket: string;
  region: string;
  pathStyle: boolean;
  s3Flavor?: "standard" | "oss" | "kodo";
  prefix: string;
  usedBy: number;
  hasCredentials: boolean;
  current: boolean;
}

export interface SyncVault {
  root: string;
  name: string;
  connectionId: string;
  provider: "webdav" | "s3";
  endpoint: string;
  bucket: string;
  prefix: string;
  /** The connection's S3 flavour, for the provider named in the list. */
  s3Flavor?: "standard" | "oss" | "kodo";
}

/** One repository this vault writes to: its connection, remote folder and
 *  the last run that backend saw on this device. */
export interface SyncBackend {
  connectionId: string;
  provider: "webdav" | "s3";
  endpoint: string;
  bucket: string;
  prefix: string;
  s3Flavor?: "standard" | "oss" | "kodo";
  encrypted: boolean;
  active: boolean;
  last?: SyncLast | null;
}

export interface SyncSettings {
  configured: boolean;
  config?: SyncConfig;
  hasCredentials?: boolean;
  hasEncryptionPassword?: boolean;
  connections?: SyncConnection[];
  /** This vault's backends, the active one first; each keeps its own
   *  remote folder, baseline and last run. */
  backends?: SyncBackend[];
  /** The connection whose backend syncs now. */
  activeBackendId?: string;
}

export interface SyncStatus {
  configured: boolean;
  last?: SyncLast | null;
  /** The Cloud Sync plugin still holds a connection for this folder. */
  pluginConfigured?: boolean;
  /** …and is switched on: the two syncs would write different bases. */
  pluginRunning?: boolean;
}

export interface SyncPreview {
  uploaded: number;
  downloaded: number;
  removedRemote: number;
  removedLocal: number;
  conflicts: number;
  moved: number;
  unchanged: number;
  uploadBytes: number;
  downloadBytes: number;
  emptyScan: boolean;
  bulkDelete: boolean;
  /** No baseline yet and the remote has files: the first run needs a
   *  preview and a confirmation. */
  firstReconcile?: boolean;
}

export interface SyncReply {
  result: SyncResult;
  base: unknown;
}

const parse = <T>(json: string): T => JSON.parse(json) as T;

export const syncSettingsGet = (root: string): Promise<SyncSettings> =>
  commands.sync_settings_get(root).then((json) => parse<SyncSettings>(json));

export const syncSettingsSave = (
  root: string,
  config: SyncConfig,
  credentials: SyncCredentials,
): Promise<void> =>
  commands
    .sync_settings_save(
      root,
      JSON.stringify(config),
      JSON.stringify(credentials),
    )
    .then(() => undefined);

export const syncConnectionUpdate = (
  connectionId: string,
  config: SyncConfig,
  credentials: SyncCredentials,
  defaultPrefix: string | null = null,
): Promise<{ changed: boolean; vaults: number }> =>
  commands
    .sync_connection_update(
      connectionId,
      JSON.stringify(config),
      JSON.stringify(credentials),
      defaultPrefix,
    )
    .then((json) => parse<{ changed: boolean; vaults: number }>(json));

export interface PluginImport {
  provider: "webdav" | "s3";
  prefix: string;
  encrypted: boolean;
  files: number;
}

export const syncPluginImport = (root: string): Promise<PluginImport> =>
  commands.sync_plugin_import(root).then((json) => parse<PluginImport>(json));

export const syncForkVault = (root: string): Promise<void> =>
  commands.sync_fork_vault(root).then(() => undefined);

export const syncSettingsForget = (root: string): Promise<void> =>
  commands.sync_settings_forget(root).then(() => undefined);

export const syncVaults = (): Promise<SyncVault[]> =>
  commands.sync_vaults().then((json) => parse<SyncVault[]>(json));

export const syncStatus = (root: string): Promise<SyncStatus> =>
  commands.sync_status(root).then((json) => parse<SyncStatus>(json));

export interface SyncLock {
  locked: boolean;
  startedAt?: string;
  /** The lock's exact bytes; unlocking passes them back. */
  token?: string;
}

export const syncLock = (root: string): Promise<SyncLock> =>
  commands.sync_lock(root).then((json) => parse<SyncLock>(json));

export const syncUnlock = (
  root: string,
  token: string,
): Promise<{ state: "unlocked" | "noLock" }> =>
  commands
    .sync_unlock(root, token)
    .then((json) => parse<{ state: "unlocked" | "noLock" }>(json));

export const syncPreview = (root: string): Promise<SyncPreview> =>
  commands.sync_preview(root).then((json) => parse<SyncPreview>(json));

export const syncRunSaved = (
  root: string,
  allowEmptyScan = false,
  allowBulkDelete = false,
  allowFirstReconcile = false,
  openPaths: string[] = [],
): Promise<SyncReply> =>
  commands
    .sync_run_saved(
      root,
      allowEmptyScan,
      allowBulkDelete,
      allowFirstReconcile,
      openPaths,
    )
    .then((json) => parse<SyncReply>(json));

export const syncAcceptRemote = (root: string): Promise<void> =>
  commands.sync_accept_remote(root).then(() => undefined);

export interface SyncConflict {
  path: string;
  name: string;
  size: number;
  modifiedMs?: number | null;
}

interface SyncHistoryVersion {
  hash: string;
  size: number;
  at: string;
  device?: string | null;
  until?: string | null;
}

export interface SyncHistory {
  format: string;
  current: Record<string, { at: string; device?: string | null }>;
  versions: Record<string, SyncHistoryVersion[]>;
  head?: string | null;
  previous?: string | null;
  keep: { days: number; at: string };
}

export const syncConflicts = (root: string): Promise<SyncConflict[]> =>
  commands.sync_conflicts(root).then((json) => parse<SyncConflict[]>(json));

export const syncHistory = (root: string): Promise<SyncHistory | null> =>
  commands.sync_history(root).then((json) => parse<SyncHistory | null>(json));

export const syncRestore = (
  root: string,
  path: string,
  hash: string,
  openPaths: string[] = [],
): Promise<{ path: string }> =>
  commands
    .sync_restore(root, path, hash, openPaths)
    .then((json) => parse<{ path: string }>(json));

interface HubDevice {
  id: string;
  name: string;
  readOnly: boolean;
  pairedAt: string;
  online: boolean;
  lastSeen?: string | null;
}

export interface HubPairing {
  code: string;
  readOnly: boolean;
  expiresAt: string;
}

interface HubStatus {
  repoId: string;
  bind: string;
  port: number;
  address: string;
  baseUrl: string;
  lanAddresses: string[];
  pairing?: HubPairing | null;
  devices: HubDevice[];
}

export type HubReply =
  | { running: false; lanAddresses: string[] }
  | { running: true; localConnectionId: string; status: HubStatus };

export interface HubStartReply extends HubStatus {
  localConnectionId: string;
}

export interface HubAnnouncement {
  name: string;
  address: string;
  repoId: string;
  source: "mdns" | "udp" | "mdns+udp";
}

export interface HubPairReply {
  repoId: string;
  username: string;
  token: string;
  readOnly: boolean;
  device: HubDevice;
}

export const hubDiscover = (timeoutMs = 2500): Promise<HubAnnouncement[]> =>
  commands
    .hub_discover(timeoutMs)
    .then((json) => parse<HubAnnouncement[]>(json));

export const hubStart = (
  root: string,
  readOnly: boolean,
  port: number | null = null,
  bind: string | null = null,
): Promise<HubStartReply> =>
  commands
    .hub_start(root, readOnly, port, bind)
    .then((json) => parse<HubStartReply>(json));

export const hubStop = (): Promise<void> =>
  commands.hub_stop().then(() => undefined);

export const hubStatus = (): Promise<HubReply> =>
  commands.hub_status().then((json) => parse<HubReply>(json));

export const hubCode = (readOnly: boolean): Promise<HubPairing> =>
  commands.hub_code(readOnly).then((json) => parse<HubPairing>(json));

export const hubPairingQr = (): Promise<string> => commands.hub_pairing_qr();

export const hubRevoke = (deviceId: string): Promise<boolean> =>
  commands.hub_revoke(deviceId);

export const hubBind = (
  root: string,
): Promise<{ connectionId: string; baseUrl: string }> =>
  commands
    .hub_bind(root)
    .then((json) => parse<{ connectionId: string; baseUrl: string }>(json));

export const hubClear = (): Promise<void> =>
  commands.hub_clear().then(() => undefined);

export const hubPair = (
  address: string,
  code: string,
  device: string,
): Promise<HubPairReply> =>
  commands
    .hub_pair(address, code, device)
    .then((json) => parse<HubPairReply>(json));
