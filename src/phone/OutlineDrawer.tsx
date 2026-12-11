import { useRef } from "react";
import { createPortal } from "react-dom";
import type { Strings } from "../i18n/strings";
import { usePresenceProps } from "../engine/motion/usePresence";
import { layerRoot } from "../engine/tokens/layers";
import { useKeyScope } from "../utils/keys/useKeyScope";
import { plainInline } from "../utils/markdown-plain";
import "./OutlineDrawer.css";

/** One heading of the document, as the drawer lists it. */
export interface OutlineEntry {
  /** Its place among the headings: what the editor jumps by. */
  index: number;
  level: number;
  text: string;
  /** The heading the reader is in. */
  current: boolean;
  onSelect: () => void;
}

/**
 * The document's outline, pulled in from the left over the page: a narrow
 * drawer (78% at most) rather than a bottom sheet, so the heading levels
 * read as a structure while the text stays in view behind it. A tap outside,
 * Back or a heading leaves it; a heading scrolls there first.
 */
export function OutlineDrawer({
  t,
  entries,
  onClose,
}: {
  t: Strings;
  entries: OutlineEntry[];
  onClose: () => void;
}) {
  const presence = usePresenceProps<HTMLDivElement>();
  const open = presence["data-state"] === "open";
  useKeyScope(open, { close: onClose });
  // The tap that opened it can click a scrim that appeared under the same
  // finger; only a press that began on the scrim counts.
  const pressed = useRef(false);
  return createPortal(
    <div
      {...presence}
      className="outline-scrim"
      onPointerDown={() => (pressed.current = true)}
      onClick={(e) => {
        if (!pressed.current || e.target !== e.currentTarget) return;
        pressed.current = false;
        onClose();
      }}
    >
      <aside
        className="outline-drawer"
        role="dialog"
        aria-label={t.phoneDocActionOutline}
      >
        <div className="outline-drawer-head tx-section-label">
          {t.phoneDocActionOutline}
        </div>
        <div className="outline-drawer-list">
          {/* The heading being read may be far down a long outline. */}
          {entries.map((entry) => (
            <button
              key={entry.index}
              type="button"
              data-depth={entry.level}
              aria-current={entry.current ? "location" : undefined}
              ref={
                entry.current
                  ? (el) => el?.scrollIntoView?.({ block: "nearest" })
                  : undefined
              }
              className={
                "outline-row" + (entry.current ? " outline-row-current" : "")
              }
              onClick={() => {
                onClose();
                entry.onSelect();
              }}
            >
              <span className="outline-row-label">
                {plainInline(entry.text)}
              </span>
            </button>
          ))}
        </div>
      </aside>
    </div>,
    layerRoot("sheet"),
  );
}
