import { useMemo } from "react";
import { windowIpc } from "../platform/ipc";
import type { TreeDraft, TreeRowActions, TreeShared } from "./tree-shared";

const openInNewWindow = (path: string) =>
  void windowIpc.openPathInNewWindow(path).catch(() => undefined);

/** What the tree's rows read: the folders' state, and the row actions apart
 *  from it, which keep while the folders are read again. */
export function useTreeContexts(
  input: Omit<
    TreeShared,
    | keyof TreeRowActions
    | "newDocument"
    | "dropInto"
    | "emptyState"
    | "noResults"
    | "onRootCount"
  > & {
    desktop: boolean;
    dropInto: string | null | undefined;
    onRowMenu: NonNullable<TreeRowActions["onRowMenu"]>;
    /** Null where rows aren't touched (the desktop). */
    onRowHold: TreeRowActions["onRowHold"];
    onRowPointerDown: NonNullable<TreeRowActions["onRowPointerDown"]>;
    /** A click with ⌘/Ctrl or Shift picks rows; null on a phone. */
    onRowPick: NonNullable<TreeRowActions["onRowPick"]>;
    newDocumentLabel: string;
    setDraft: (draft: TreeDraft) => void;
    root: string;
    /** The phone home's empty vault and its search's no-results; null
     *  everywhere else. */
    emptyState?: TreeShared["emptyState"];
    noResults?: TreeShared["noResults"];
    onRootCount?: TreeShared["onRootCount"];
  },
): { rowActions: TreeRowActions; shared: TreeShared } {
  const { desktop, onRowMenu, onRowHold, onRowPointerDown, onRowPick } = input;
  const rowActions = useMemo<TreeRowActions>(
    () => ({
      onRowMenu: desktop ? onRowMenu : null,
      onRowHold,
      onRowPointerDown: desktop ? onRowPointerDown : null,
      openInNewWindow: desktop ? openInNewWindow : null,
      onRowPick,
    }),
    [desktop, onRowMenu, onRowHold, onRowPointerDown, onRowPick],
  );
  const {
    sort,
    scope,
    filter,
    showHidden,
    versions,
    stale,
    refreshed,
    openFolders,
    openMemory,
    session,
    collapsed,
    dropInto,
    draft,
    finishDraft,
    newDocumentLabel,
    setDraft,
    root,
    reveal,
  } = input;
  const shared = useMemo<TreeShared>(
    () => ({
      sort,
      scope,
      filter,
      showHidden,
      versions,
      stale,
      refreshed,
      openFolders,
      openMemory,
      session,
      collapsed,
      dropInto: dropInto ?? null,
      ...rowActions,
      draft,
      finishDraft,
      newDocument: desktop
        ? {
            label: newDocumentLabel,
            start: () => setDraft({ dir: root, kind: "document" }),
          }
        : null,
      emptyState: input.emptyState ?? null,
      noResults: input.noResults ?? null,
      onRootCount: input.onRootCount ?? null,
      reveal,
    }),
    [
      sort,
      scope,
      filter,
      showHidden,
      versions,
      stale,
      refreshed,
      openFolders,
      openMemory,
      session,
      collapsed,
      dropInto,
      desktop,
      rowActions,
      draft,
      finishDraft,
      setDraft,
      root,
      newDocumentLabel,
      input.emptyState,
      input.noResults,
      input.onRootCount,
      reveal,
    ],
  );
  return { rowActions, shared };
}
