import { useEffect } from "react";
import { useLatestCallback } from "../utils/hooks/useLatest";
import type { FileOpenHow } from "./tree-shared";
import { useNoteCount } from "./note-count";

/** The panel's own wiring: the tree's open handler, held as one value for
 *  the tree's life so a row redraws only when it changes, and the folder's
 *  note count, reported to a caller that draws the foot itself (the view
 *  column). One hook, so the tree component stays within the hook count. */
export function useTreePanel(
  base: string,
  onFileSelect: (path: string, how?: FileOpenHow) => void,
  onNoteCount?: (label: string | null) => void,
) {
  const select = useLatestCallback(onFileSelect);
  const noteCount = useNoteCount(base);
  useEffect(() => {
    onNoteCount?.(noteCount);
  }, [noteCount, onNoteCount]);
  return { select, noteCount };
}
