import type { SearchEntry } from "./settings-search";
import { createSubscribers } from "../utils/store";
import { askProviders } from "./provider-target";

/**
 * Settings on the desktop: one dialog floating over the window (the board
 * ui-d-settings), opened from ⌘, the rail's gear or the app menu. A page
 * picked in its list shows in its content column; a plugin's page shows
 * there too. This is what ties the two: the dialog's state, and a request
 * to open it at a page (a search result in the sidebar, a plugin's card).
 */
/** The prefix a plugin's page carries in the dialog's page id. */
export const PLUGIN_PAGE_PREFIX = "plugin:";

export function pluginPageId(id: string): string {
  return PLUGIN_PAGE_PREFIX + id;
}

export interface SettingsDialogOpen {
  page: string;
  /** A row to go to there - a search result's. */
  jump?: SearchEntry;
  /** Counts requests: one made while the dialog is open goes to its page
   *  from wherever it was. */
  request: number;
}

let dialog: SettingsDialogOpen | null = null;
let requests = 0;
const { subscribe, publish } = createSubscribers();

export function settingsDialogOpen(): SettingsDialogOpen | null {
  return dialog;
}

export function showSettingsDialog(page = "general", jump?: SearchEntry): void {
  dialog = { page, jump, request: ++requests };
  publish();
}

/** Sends the dialog already open to `page`, keeping its `request`: the
 *  content column changes in place, with no remount (what showSettingsDialog's
 *  bumped `request` would cause - the dialog closing and reopening). No-op
 *  if the dialog is not open. */
export function askSettingsPage(page: string): void {
  if (!dialog) return;
  dialog = { ...dialog, page };
  publish();
}

export function closeSettingsDialog(): void {
  if (!dialog) return;
  dialog = null;
  publish();
}

export const onSettingsDialogChange = subscribe;

/** Asks the window to show Settings at `page`, at a search result's row. */
export const OPEN_SETTINGS_PAGE_EVENT = "textus:open-settings-page";

export interface SettingsPageRequest {
  page: string;
  jump?: SearchEntry;
}

/** Page ids that are a place on another page now: the deep link `providers`
 *  opens Models, scrolled to its Providers group. */
const MOVED: Record<string, { page: string; ask: () => void }> = {
  providers: { page: "models", ask: askProviders },
};

/** The page a request for `page` shows, asking for the place on it if the id
 *  moved. The window calls it for each request, so every sender of the event
 *  (code, tests) gets the same. */
export function resolveSettingsPage(page: string): string {
  const moved = MOVED[page];
  moved?.ask();
  return moved?.page ?? page;
}

export function openSettingsPage(page: string, jump?: SearchEntry): void {
  window.dispatchEvent(
    new CustomEvent<SettingsPageRequest>(OPEN_SETTINGS_PAGE_EVENT, {
      detail: { page, jump },
    }),
  );
}

/** "Connect…" on a model row: Models, at the Providers group, with
 *  `provider` selected. */
export function showProvider(provider: string): void {
  askProviders(provider);
  openSettingsPage("providers");
}
