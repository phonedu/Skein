// @vitest-environment jsdom

import { render } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

const edgeSwipe = vi.fn();
vi.mock("../platform/native-files", () => ({
  nativeFiles: {
    edgeSwipe: (...args: unknown[]) => edgeSwipe(...args),
    onBack: () => {},
  },
}));
vi.mock("../platform/capabilities", async (importOriginal) => ({
  ...(await importOriginal<object>()),
  hasSystemBack: true,
}));

const { usePushedSidebar } = await import("./usePushedSidebar");

/** The left edge belongs to Android's back gesture: with the sidebar closed
 *  or open, the app never asks the system to keep the gesture off it, so
 *  back works from both edges. */
describe("a phone's sidebar and Android's back gesture", () => {
  it("never reserves the left edge", () => {
    const Host = ({ open }: { open: boolean }) => {
      usePushedSidebar(true, open, () => {}, "a");
      return null;
    };
    const { rerender, unmount } = render(<Host open={false} />);
    rerender(<Host open />);
    unmount();
    expect(edgeSwipe).not.toHaveBeenCalled();
  });
});
