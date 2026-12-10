import { useSyncExternalStore } from "react";
import { NO_BLOCK, type CaretBlock } from "../editor/caret-block";
import {
  caretBlockOf,
  subscribeCaretBlocks,
} from "../editor/caret-block-store";
import { subscribeSplit, tabInUse } from "../engine/layout/store";

/** What is on at the caret of one document, kept current: nothing while
 *  another document is in use. */
export function useCaretBlock(tabId: string): CaretBlock {
  const block = useSyncExternalStore(subscribeCaretBlocks, () =>
    caretBlockOf(tabId),
  );
  const inUse = useSyncExternalStore(
    subscribeSplit,
    () => tabInUse() === tabId,
  );
  return inUse ? block : NO_BLOCK;
}
