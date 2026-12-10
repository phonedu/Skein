import { isPhoneLayout as phoneLayout, onLayoutMode } from "./layout-mode";
import { isMobileApp, isPlayground } from "./capabilities";

/**
 * Whether the phone's layout is in use now. Never on a desktop: a narrow
 * desktop window is still a desktop. 600–839 is the folded phone's or a
 * small tablet's shell (the desktop's columns at a narrower width); 840 and
 * up is the tablet's. See layout-mode.ts.
 */
export function isPhoneLayout(): boolean {
  return phoneLayout();
}

/** Calls `changed` as the screen crosses one of the shells' widths
 *  (rotation, split screen, a foldable opened); returns the stop. */
export function onPhoneLayout(changed: () => void): () => void {
  return onLayoutMode(changed);
}

/** Whether the shell's class follows the width at all (the apps, and the
 *  playground a page may show at a phone's width). window-chrome.ts asks
 *  before it subscribes. */
export function layoutFollowsWidth(): boolean {
  return isMobileApp || isPlayground;
}

/** Calls `changed` as the class changes; returns the stop. */
export function onLayoutClass(changed: () => void): () => void {
  return onLayoutMode(changed);
}
