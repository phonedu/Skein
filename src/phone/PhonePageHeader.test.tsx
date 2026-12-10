// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import en from "../i18n/locales/en";
import type { Strings } from "../i18n/strings";
import type { OpenFolder } from "../app/useOpenFolder";
import { PHONE_PAGE_MORE_EVENT } from "../utils/events";
import { PhonePageHeader } from "./PhonePageHeader";

vi.mock("../platform/menu-events", () => ({
  emitToThisWindow: vi.fn(),
}));

import { emitToThisWindow } from "../platform/menu-events";

afterEach(cleanup);

const folder = {
  folder: "/notes",
  treeRoot: "/notes",
  setTreeRoot: vi.fn(),
  revealed: null,
  openFolder: vi.fn(),
  openFolderDialog: vi.fn(),
  closeFolder: vi.fn(),
  // cast: the dev window's extra test hooks, typed in src/dev/dev-window.d.ts
} as unknown as OpenFolder;

const renderHeader = () => {
  const onCapture = vi.fn();
  render(
    <PhonePageHeader
      t={en as Strings}
      openFolder={folder}
      onCapture={onCapture}
    />,
  );
  return { onCapture };
};

describe("the phone home's fixed top", () => {
  it("names the library and keeps the bar's actions in the row", () => {
    renderHeader();
    expect(screen.getByRole("button", { name: /notes/ })).toBeTruthy();
    expect(screen.getByRole("button", { name: en.todayCapture })).toBeTruthy();
    expect(
      screen.getByRole("button", { name: en.phoneMoreActions }),
    ).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: en.settingsTitle }));
    expect(emitToThisWindow).toHaveBeenCalledWith("menu-settings");
  });

  it("asks the library for its More sheet", () => {
    renderHeader();
    const heard = vi.fn();
    window.addEventListener(PHONE_PAGE_MORE_EVENT, heard);
    fireEvent.click(screen.getByRole("button", { name: en.phoneMoreActions }));
    expect((heard.mock.calls[0][0] as CustomEvent).detail).toBe("files");
    window.removeEventListener(PHONE_PAGE_MORE_EVENT, heard);
  });

  it("keeps the capture in the bar", () => {
    const { onCapture } = renderHeader();
    fireEvent.click(screen.getByRole("button", { name: en.todayCapture }));
    expect(onCapture).toHaveBeenCalledOnce();
  });
});
