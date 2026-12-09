// The phone home's fixed top: the library chip, its actions and 记一句.
// The file tree below it scrolls; this row does not.
import type { OpenFolder } from "../app/useOpenFolder";
import type { Strings } from "../i18n/strings";
import { MoreIcon, PlusIcon, SettingsIcon } from "../engine/controls/icons";
import { emitToThisWindow } from "../platform/menu-events";
import { PHONE_PAGE_MORE_EVENT } from "../utils/events";
import { VaultButton } from "../vaults/VaultButton";
import { vaultName } from "../vaults/vault-model";
import "./PhonePageHeader.css";

export function PhonePageHeader({
  t,
  openFolder,
  onCapture,
}: {
  t: Strings;
  openFolder: OpenFolder;
  /** 记一句: the day's one high-frequency action, in the bar's row. */
  onCapture: () => void;
}) {
  const place = openFolder.folder ?? openFolder.treeRoot ?? "";
  return (
    <div className="ptop">
      <VaultButton
        t={t}
        openFolder={openFolder}
        variant="today"
        current={place || null}
        name={place ? vaultName(place) : t.menuOpenFolder}
      />
      <span className="ptop-spacer" />
      <button
        type="button"
        className="ptop-ic"
        aria-label={t.todayCapture}
        title={t.todayCapture}
        onClick={onCapture}
      >
        <PlusIcon />
      </button>
      <button
        type="button"
        className="ptop-ic"
        aria-label={t.phoneMoreActions}
        onClick={() =>
          window.dispatchEvent(
            new CustomEvent(PHONE_PAGE_MORE_EVENT, { detail: "files" }),
          )
        }
      >
        <MoreIcon />
      </button>
      <button
        type="button"
        className="ptop-ic"
        aria-label={t.settingsTitle}
        onClick={() => emitToThisWindow("menu-settings")}
      >
        <SettingsIcon />
      </button>
    </div>
  );
}
