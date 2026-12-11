// @vitest-environment jsdom

import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import en from "../i18n/locales/en";
import { OutlineDrawer, type OutlineEntry } from "./OutlineDrawer";

function entries(): OutlineEntry[] {
  return [
    { index: 0, level: 1, text: "Opening", current: true, onSelect: vi.fn() },
    { index: 1, level: 2, text: "Details", current: false, onSelect: vi.fn() },
  ];
}

afterEach(cleanup);

describe("the outline drawer", () => {
  it("lists headings by level, marks the one in view and closes on a pick", () => {
    const list = entries();
    const onClose = vi.fn();
    render(<OutlineDrawer t={en} entries={list} onClose={onClose} />);
    expect(
      screen.getByRole("dialog", { name: en.phoneDocActionOutline }),
    ).toBeTruthy();
    const opening = screen.getByText("Opening").closest("button")!;
    const details = screen.getByText("Details").closest("button")!;
    expect(opening.getAttribute("aria-current")).toBe("location");
    expect(details.getAttribute("aria-current")).toBeNull();
    expect(details.dataset.depth).toBe("2");
    fireEvent.click(opening);
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(list[0].onSelect).toHaveBeenCalledTimes(1);
  });

  it("closes on a press that began on the dimmed page", () => {
    const onClose = vi.fn();
    render(<OutlineDrawer t={en} entries={entries()} onClose={onClose} />);
    const scrim = document.querySelector(".outline-scrim")!;
    fireEvent.pointerDown(scrim);
    fireEvent.click(scrim);
    expect(onClose).toHaveBeenCalledTimes(1);
  });
});
