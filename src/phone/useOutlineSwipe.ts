import { useEffect, useRef } from "react";
import { scaledPx } from "../engine/tokens/chrome-scale";
import { across, scrollsAcross } from "../utils/gesture";

/** How far a finger moves across before it counts as a swipe. */
const SWIPE = 48;

/**
 * A rightward swipe across the document pulls the outline drawer in. The
 * screen's edges belong to Android's back gesture, so the page itself is
 * the surface this reads; a drag that made a text selection, or that
 * scrolls something sideways, is that thing's.
 */
export function useOutlineSwipe(enabled: boolean, onOpen: () => void): void {
  const open = useRef(onOpen);
  open.current = onOpen;
  useEffect(() => {
    if (!enabled) return;
    let start: { x: number; y: number } | null = null;
    const down = (e: TouchEvent) => {
      const t = e.touches[0];
      start =
        e.touches.length === 1 && t && !scrollsAcross(e.target)
          ? { x: t.clientX, y: t.clientY }
          : null;
    };
    const up = (e: TouchEvent) => {
      const t = e.changedTouches[0];
      const dx = start && t ? across(start, t) : null;
      const selected = (document.getSelection()?.toString() ?? "") !== "";
      if (dx !== null && dx > 0 && dx > scaledPx(SWIPE) && !selected)
        open.current();
      start = null;
    };
    window.addEventListener("touchstart", down, { passive: true });
    window.addEventListener("touchend", up, { passive: true });
    return () => {
      window.removeEventListener("touchstart", down);
      window.removeEventListener("touchend", up);
    };
  }, [enabled]);
}
