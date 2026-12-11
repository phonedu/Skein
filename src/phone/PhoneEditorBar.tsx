// The document page's top row on the phone: back to the library home, the
// document's name, Textus AI, and ⋯ for the document's action sheet (a
// plugin page in front gets its own). The phone has no tab strip - the
// library is the navigation - so what the desktop puts in a right-click
// menu lives in this sheet.
import { useMemo, useState, useSyncExternalStore, type ReactNode } from "react";
import type { Strings } from "../i18n/strings";
import { TextusAiButton } from "../ai/TextusAiSwitch";
import {
  ActionSheet,
  type ActionSheetItem,
} from "../engine/controls/ActionSheet";
import { Presence } from "../engine/motion/usePresence";
import { showNotice } from "../engine/controls/notices";
import {
  BackChevronIcon,
  LockIcon,
  PluginsTabIcon,
} from "../engine/controls/icons";
import {
  contextItemsVersion,
  contributedContextItems,
  subscribeContextItems,
} from "../registry/context-menu-items";
import { TOGGLE_FIND_REPLACE_EVENT } from "../utils/events";
import {
  CommandPaletteActionIcon,
  OutlineActionIcon,
  FindActionIcon,
  SourceActionIcon,
  ShareActionIcon,
} from "./PhoneEditorBarIcons";
import { emitToThisWindow } from "../platform/menu-events";
import { nativeFiles } from "../platform/native-files";
import { parseHeadings } from "../files/outline-parse";
import { currentHeading } from "../files/outline-current";
import { noteJump } from "../editor/nav-history";
import { setTabJump } from "../editor/tab-jump";
import { OutlineDrawer } from "./OutlineDrawer";
import { useOutlineSwipe } from "./useOutlineSwipe";
import "./PhoneEditorBar.css";

export function PhoneEditorBar({
  t,
  title,
  sub,
  path,
  content,
  tabId,
  showAgent,
  agentOpen,
  agentShortcut,
  onBack,
  onToggleAgent,
  pluginView,
  tabSwitcher,
  readOnly,
  onToggleReadOnly,
}: {
  t: Strings;
  title: string;
  /** Where the document lives in its library ("交付"), when not at the
   *  root: the board keeps the name and its folder on two lines. */
  sub?: string | null;
  /** The document on disk; Share is offered once it has one. */
  path?: string | null;
  /** Its text, for the outline (the document page's own copy). */
  content: string;
  /** The tab whose editor the outline scrolls. */
  tabId: string;
  /** The AI panel can be opened: chat is on, or the tour needs it. */
  showAgent: boolean;
  agentOpen: boolean;
  agentShortcut: string;
  onBack: () => void;
  onToggleAgent: () => void;
  /** The active tab's plugin page, when it is one: its actions replace the
   *  document's (a document's outline and find mean nothing on a page). */
  pluginView?: { plugin: string; view: string } | null;
  /** The phone's tabs, behind the document's name. */
  tabSwitcher?: ReactNode;
  /** Reading mode: the bar shows its padlock, and the tap allows changes. */
  readOnly?: boolean;
  onToggleReadOnly?: () => void;
}) {
  const [sheetOpen, setSheetOpen] = useState(false);
  const [outlineOpen, setOutlineOpen] = useState(false);
  // A plugin's own buttons over its page ("view/title"), as the desktop
  // draws them beside the view.
  useSyncExternalStore(subscribeContextItems, contextItemsVersion);
  const viewActions = useMemo(
    () =>
      pluginView
        ? contributedContextItems("view/title", {
            path: null,
            view: pluginView.view,
          }).map((item) => ({ label: item.label, onSelect: item.onSelect }))
        : [],
    [pluginView],
  );

  // The outline is read when it is opened, not on every keystroke.
  const outline = useMemo(
    () =>
      outlineOpen
        ? parseHeadings(content)
            .map((heading, index) => ({ heading, index }))
            .filter(({ heading }) => heading.text.trim())
        : [],
    [outlineOpen, content],
  );
  const at = useMemo(
    () => (outlineOpen ? currentHeading(tabId) : -1),
    [outlineOpen, tabId],
  );

  const openOutline = () => {
    if (!parseHeadings(content).some((heading) => heading.text.trim()))
      return showNotice(t.outlineEmpty);
    setOutlineOpen(true);
  };

  const paletteItem: ActionSheetItem = {
    label: t.menuCommandPalette,
    Icon: CommandPaletteActionIcon,
    onSelect: () => {
      setSheetOpen(false);
      void import("../app/command-palette-entry").then((m) =>
        m.openCommandPalette(),
      );
    },
  };
  const pluginsItem: ActionSheetItem = {
    label: t.pluginsTitle,
    Icon: PluginsTabIcon,
    onSelect: () => {
      setSheetOpen(false);
      void import("../plugins/views/plugin-launcher").then((m) =>
        m.openPluginLauncher(),
      );
    },
  };
  // A plugin page keeps its own life: its view's actions, the palette and
  // the launcher; the document's outline, find, source and share mean
  // nothing here.
  const items: (ActionSheetItem | "separator")[] = pluginView
    ? [
        ...viewActions,
        ...(viewActions.length ? (["separator"] as const) : []),
        paletteItem,
        pluginsItem,
      ]
    : [
        {
          label: t.phoneDocActionOutline,
          Icon: OutlineActionIcon,
          onSelect: openOutline,
        },
        {
          label: t.phoneDocActionFind,
          Icon: FindActionIcon,
          onSelect: () =>
            window.dispatchEvent(new CustomEvent(TOGGLE_FIND_REPLACE_EVENT)),
        },
        {
          label: t.menuToggleSourceMode,
          Icon: SourceActionIcon,
          onSelect: () => emitToThisWindow("menu-toggle-source-mode"),
        },
        // App-wide actions, with this document in front: the palette's
        // document commands (export, modes) and a plugin that works on the
        // document had no way in from this page before.
        paletteItem,
        pluginsItem,
        {
          label: t.phoneDocActionShare,
          Icon: ShareActionIcon,
          // A document that has not been saved has nothing to hand on.
          disabled: !path,
          onSelect: () => {
            if (path) void nativeFiles.share(path).catch(() => {});
          },
        },
      ];

  // A rightward swipe across the page pulls the outline in; the edges are
  // Android's back gesture.
  useOutlineSwipe(!pluginView && !sheetOpen && !outlineOpen && !agentOpen, openOutline);

  return (
    <>
      <div className="phone-editor-bar">
        <button
          type="button"
          className="pe-ic"
          aria-label={t.phoneBackToLibrary}
          onClick={onBack}
        >
          <BackChevronIcon />
        </button>
        {tabSwitcher ?? (
          <div className={`pe-title${sub ? " pe-title-sub" : ""}`}>
            <span className="pe-name">{title}</span>
            {sub && <span className="pe-path">{sub}</span>}
          </div>
        )}
        {readOnly && onToggleReadOnly && (
          <button
            type="button"
            className="pe-ic pe-lock"
            aria-label={t.readOnlyLock}
            onClick={onToggleReadOnly}
          >
            <LockIcon />
          </button>
        )}
        <TextusAiButton
          className="pe-ic pe-ai"
          panelOpen={agentOpen}
          showPanel={showAgent}
          shortcut={agentShortcut}
          onTogglePanel={onToggleAgent}
        />
        <button
          type="button"
          className="pe-ic pe-more"
          aria-label={t.phoneMoreActions}
          aria-haspopup="menu"
          aria-expanded={sheetOpen}
          onClick={() => setSheetOpen(true)}
        >
          <svg
            viewBox="0 0 24 24"
            fill="currentColor"
            stroke="none"
            aria-hidden
          >
            <circle cx="5" cy="12" r="1.7" />
            <circle cx="12" cy="12" r="1.7" />
            <circle cx="19" cy="12" r="1.7" />
          </svg>
        </button>
      </div>
      <Presence show={sheetOpen}>
        {sheetOpen && (
          <ActionSheet
            head={title}
            items={items}
            onClose={() => setSheetOpen(false)}
          />
        )}
      </Presence>
      <Presence show={outlineOpen}>
        {outlineOpen && (
          <OutlineDrawer
            t={t}
            entries={outline.map(({ heading, index }) => ({
              index,
              level: heading.level,
              text: heading.text,
              current: index === at,
              onSelect: () => {
                // The editor scrolls there as every jump does (revealPosition).
                noteJump();
                setTabJump(tabId, { kind: "outline", index }, true);
              },
            }))}
            onClose={() => setOutlineOpen(false)}
          />
        )}
      </Presence>
    </>
  );
}
