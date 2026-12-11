// @vitest-environment jsdom

import { render } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { useOutlineSwipe } from "./useOutlineSwipe";

function swipe(x1: number, y1: number, x2: number, y2: number) {
  const fire = (type: string, x: number, y: number) => {
    const event = new Event(type, { bubbles: true });
    Object.assign(
      event,
      type === "touchstart"
        ? { touches: [{ clientX: x, clientY: y }] }
        : { changedTouches: [{ clientX: x, clientY: y }] },
    );
    window.dispatchEvent(event);
  };
  fire("touchstart", x1, y1);
  fire("touchend", x2, y2);
}

describe("the outline's page swipe", () => {
  it("opens on a rightward swipe and ignores a leftward one", () => {
    const onOpen = vi.fn();
    const Host = ({ enabled }: { enabled: boolean }) => {
      useOutlineSwipe(enabled, onOpen);
      return null;
    };
    render(<Host enabled />);
    swipe(300, 600, 200, 600);
    expect(onOpen).not.toHaveBeenCalled();
    swipe(280, 600, 460, 610);
    expect(onOpen).toHaveBeenCalledTimes(1);
  });

  it("stays still while it is off", () => {
    const onOpen = vi.fn();
    const Host = () => {
      useOutlineSwipe(false, onOpen);
      return null;
    };
    render(<Host />);
    swipe(280, 600, 460, 610);
    expect(onOpen).not.toHaveBeenCalled();
  });
});
