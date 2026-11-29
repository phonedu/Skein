// Settings as the phone's page: fullscreen, the nav list first, and a
// pushed page - under a back row - for the section itself. The desktop's
// two-column dialog is the pointer's shape; this is the thumb's.
import { useEffect, useRef, useState, type ReactNode } from "react";
import { useSettings } from "../../prefs/SettingsContext";
import type { Strings } from "../../i18n/strings";
import type { FixedShortcutGroup } from "../../registry/fixed-shortcuts";
import type { SettingsPageDef } from "../../settings/settings-pages";
import type { SearchEntry } from "../../settings/settings-search";
import { BackChevronIcon } from "../../engine/controls/icons";
import { SettingsPhoneList } from "./settings-phone-list";
import { SettingsContent } from "./settings-content";
import { settingsContentProps } from "./settings-content-props";
import { useSettingsDialogSearch } from "./settings-search";
import { useReveal, type SearchablePage } from "../../settings/SettingsSearch";
import { onBack } from "../../mobile/back";
import { Presence, usePresenceProps } from "../../engine/motion/usePresence";
import type { ShortcutCommand } from "../../settings/pages/types";
import "./settings-phone.css";

/** The pushed page's id: `initialPage` at the mount, and again whenever it
 *  changes after - a Create ask from inside the open dialog
 *  (askSettingsPage) sends a new one without remounting (SettingsHost's own
 *  effect follows it the same way; the ref here catches only the change, so
 *  the page the user already pushed to isn't undone on every render). */
function usePhonePageId(initialPage: string) {
  const [pageId, setPageId] = useState<string | null>(
    initialPage === "general" ? null : initialPage,
  );
  const lastInitialPage = useRef(initialPage);
  useEffect(() => {
    if (initialPage === lastInitialPage.current) return;
    lastInitialPage.current = initialPage;
    setPageId(initialPage === "general" ? null : initialPage);
  }, [initialPage]);
  return [pageId, setPageId] as const;
}

export function SettingsPhone(props: {
  t: Strings;
  pages: SettingsPageDef[];
  def: (id: string) => SettingsPageDef;
  /** The page the open request asked for: a deep link pushes it at once;
   *  the gear's "general" lands on the list. */
  initialPage: string;
  jump?: SearchEntry | null;
  onClose: () => void;
  marginAvailable: boolean;
  fixedShortcuts?: FixedShortcutGroup[];
  pluginCommands?: ShortcutCommand[];
  /** Opens a document in the editor, for the agent.md "edit" button. */
  onOpenFile?: (path: string) => void;
  /** Files a settings action deleted (Reset on a customized skill). */
  onFilesDeleted?: (paths: string[]) => void;
  /** The document in front, for what its project sets. */
  docPath?: string | null;
  /** The open folder, for the sync page. */
  folderRoot?: string | null;
  /** Documents with an open tab: a sync leaves them for the next run. */
  openPaths?: string[];
}) {
  const { t } = useSettings();
  const { onClose } = props;
  const [pageId, setPageId] = usePhonePageId(props.initialPage);
  const [jump, setJump] = useState<SearchEntry | null>(props.jump ?? null);
  const content = useRef<HTMLDivElement>(null);

  // The app knows settings is open - the window bar rests while it is - as
  // the desktop's dialog marks (settings-dialog.tsx).
  useEffect(() => {
    const root = document.documentElement;
    root.setAttribute("data-modal-open", "");
    return () => root.removeAttribute("data-modal-open");
  }, []);

  // Android's Back: a pushed page goes back to the list, and the list closes
  // Settings; the app's own step (the AI page, the document) is next, as
  // this was mounted over it.
  useEffect(
    () =>
      onBack(() => {
        if (pageId !== null) {
          setPageId(null);
          return true;
        }
        onClose();
        return true;
      }),
    [pageId, onClose, setPageId],
  );
  const searchPages: SearchablePage[] = props.pages.map((pageDef) => ({
    key: pageDef.id,
    name: pageDef.label(t),
    render: () => (
      <SettingsContentNode
        {...props}
        pageDef={pageDef}
        onOpenPage={setPageId}
      />
    ),
  }));

  const search = useSettingsDialogSearch({
    t,
    pages: searchPages,
    owns: true,
    onPick: (match) => {
      setPageId(match.entry.page);
      setJump(match.entry);
    },
  });

  useReveal(content, jump, () => setJump(null));

  const page = pageId === null ? null : props.def(pageId);

  return (
    <div className="settings-phone">
      {/* The list stays under the pushed page: it is what a return reveals,
          and it keeps its scroll. */}
      <div
        className="settings-phone-list"
        inert={page !== null || undefined}
        aria-hidden={page !== null || undefined}
      >
        <PhoneSettingsBar
          title={t.settingsTitle}
          backLabel={t.phoneBack}
          onBack={props.onClose}
        />
        <div className="settings-phone-body">
          {search.field}
          {search.searching ? (
            search.results
          ) : (
            <SettingsPhoneList t={t} pages={props.pages} onOpen={setPageId} />
          )}
        </div>
      </div>
      <Presence show={page !== null}>
        {page && (
          <PhoneSettingsPage>
            <PhoneSettingsBar
              title={page.label(t)}
              backLabel={t.phoneBack}
              onBack={() => setPageId(null)}
            />
            <div className="settings-phone-body">
              <div
                ref={content}
                className="settings-content-host"
                data-settings-page={page.id}
              >
                <SettingsContentNode
                  key={page.id}
                  {...props}
                  pageDef={page}
                  onOpenPage={setPageId}
                />
              </div>
            </div>
          </PhoneSettingsPage>
        )}
      </Presence>
      {search.index}
    </div>
  );
}

/** A page pushed over the list: it slides in from the edge, and back out to
 *  it as the list underneath is revealed. */
function PhoneSettingsPage({ children }: { children: ReactNode }) {
  const presence = usePresenceProps<HTMLDivElement>();
  return (
    <div className="settings-phone-page" {...presence}>
      {children}
    </div>
  );
}

/** Android's top app bar: the way back at the leading edge, as the editor's
 *  bar has it, and the title centred over an equal empty slot at the end. */
function PhoneSettingsBar(props: {
  title: string;
  backLabel: string;
  onBack: () => void;
}) {
  return (
    <div className="settings-phone-top">
      <button
        type="button"
        className="settings-phone-ic"
        aria-label={props.backLabel}
        onClick={props.onBack}
      >
        <BackChevronIcon className="settings-phone-arrow" />
      </button>
      <h1 className="settings-phone-title">{props.title}</h1>
      <span className="settings-phone-ic" aria-hidden />
    </div>
  );
}

/** The content node the search's index mounts out of sight, and the page
 *  screen shows: the same node either way, so an indexed page's shape is
 *  the one that draws. */
function SettingsContentNode(props: {
  pageDef: SettingsPageDef;
  t: Strings;
  marginAvailable: boolean;
  fixedShortcuts?: FixedShortcutGroup[];
  pluginCommands?: ShortcutCommand[];
  onOpenPage: (id: string) => void;
  onClose: () => void;
  onOpenFile?: (path: string) => void;
  onFilesDeleted?: (paths: string[]) => void;
  docPath?: string | null;
  folderRoot?: string | null;
  openPaths?: string[];
}) {
  return (
    <SettingsContent
      {...settingsContentProps({
        t: props.t,
        page: props.pageDef,
        onOpenPage: props.onOpenPage,
        onClose: props.onClose,
        marginAvailable: props.marginAvailable,
        fixedShortcuts: props.fixedShortcuts,
        pluginCommands: props.pluginCommands,
        onOpenFile: props.onOpenFile,
        onFilesDeleted: props.onFilesDeleted,
        docPath: props.docPath,
        folderRoot: props.folderRoot,
        openPaths: props.openPaths,
      })}
    />
  );
}
