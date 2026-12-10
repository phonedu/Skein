// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import { SettingsDialog } from "./settings-dialog";

/**
 * The shell's contract: a Base UI Dialog skinned to the board
 * - opaque surface, the shape/shadow tokens nearest the board's values, the
 * 980×640 base box drawn at the interface's scale - with a top row (title,
 * close) and two slots: the nav column and the page's content.
 */
const css = readFileSync("src/features/settings/settings-dialog.css", "utf8");

afterEach(cleanup);

describe("the settings dialog shell", () => {
  it("renders a dialog named 设置, with a close button and both slots", () => {
    render(
      <SettingsDialog
        t={{ settingsTitle: "设置", close: "关闭" } as never}
        open
        onClose={() => {}}
        nav={<nav data-nav />}
      >
        <div data-content />
      </SettingsDialog>,
    );
    expect(screen.getByRole("dialog", { name: "设置" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "关闭" })).toBeTruthy();
    expect(document.querySelector("[data-nav]")).toBeTruthy();
    expect(document.querySelector("[data-content]")).toBeTruthy();
  });

  it("stays closed without `open`", () => {
    render(
      <SettingsDialog
        t={{ settingsTitle: "设置", close: "关闭" } as never}
        open={false}
        onClose={() => {}}
        nav={null}
      >
        <div data-content />
      </SettingsDialog>,
    );
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("the sheet is 980×640, at the interface's scale", () => {
    // The 1040×720 board covered the window bar on a short desktop; the
    // reviewed size leaves room for it.
    expect(css).toContain("calc(980px * var(--chrome-scale, 1))");
    expect(css).toContain("calc(640px * var(--chrome-scale, 1))");
    // Clamped to the window: a small one keeps the panel whole.
    expect(css).toContain("max-width: calc(100vw");
    expect(css).toContain("max-height: calc(100vh");
    // Base UI draws neither the panel's place nor the dim: both are fixed
    // over the window, the panel above the dim (later in the portal).
    expect(css).toContain("position: fixed");
    expect(css).toContain("inset: 0");
    // The board's radius 18 and shadow 0 34px 80px land on the nearest
    // tokens; no raw values may appear instead.
    expect(css).toContain("var(--shape-m)");
    expect(css).toContain("var(--shadow-dialog)");
    expect(css).not.toMatch(/border-radius:\s*\d+px/);
    expect(css).not.toMatch(/box-shadow:\s*\d/);
  });

  it("takes the modal's layer, so nothing draws over it", () => {
    const source = readFileSync(
      "src/features/settings/settings-dialog.tsx",
      "utf8",
    );
    expect(source).toContain('layerRoot("modal")');
    // A layer's order decides; the panel picks no z-index of its own.
    expect(css).not.toContain("z-index");
  });

  it("draws a 44px glass top bar, and no hairline between nav rows", () => {
    // Design board (2026-11-22): the bar is a 44px glass strip, blur only
    // on that strip. The nav is a bare list, so the phone row's hairline
    // is hidden inside the column and left alone on the phone.
    expect(css).toMatch(/\.settings-dialog-top \{[^}]*height: 44px;/s);
    expect(css).toMatch(
      /\.settings-dialog-top \{[^}]*background: var\(--ui-surface\);/s,
    );
    expect(css).toMatch(
      /\.settings-dialog-top \{[^}]*-webkit-backdrop-filter: blur\(26px\) saturate\(160%\);[^}]*backdrop-filter: blur\(26px\) saturate\(160%\);/s,
    );
    expect(css).toMatch(
      /\.settings-dialog-top \{[^}]*border-bottom: 1px solid var\(--ui-border\);/s,
    );
    expect(css).toMatch(
      /\.settings-dialog-nav \.settings-phone-row::before \{[^}]*display: none;/s,
    );
  });

  it("says it is a modal, and the window rests while it is open", () => {
    render(
      <SettingsDialog
        t={{ settingsTitle: "设置", close: "关闭" } as never}
        open
        onClose={() => {}}
        nav={null}
      >
        <div />
      </SettingsDialog>,
    );
    const dialog = screen.getByRole("dialog");
    expect(dialog.getAttribute("aria-modal")).toBe("true");
    // The window bar rests while a modal is open (the engine's mark).
    expect(document.documentElement.hasAttribute("data-modal-open")).toBe(true);
  });
});
