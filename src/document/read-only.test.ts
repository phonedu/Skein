// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import { keepReadOnly, opensReadOnly } from "./read-only";
import { resetUiStateForTests } from "../storage/ui-state";
import { installTestLocalStorage } from "../dev/test-local-storage";

describe("a document opened from disk", () => {
  beforeEach(() => {
    installTestLocalStorage();
    localStorage.clear();
    resetUiStateForTests();
  });

  it("opens editable unless left read-only, with the setting off", () => {
    expect(opensReadOnly("/a.md", "# A", false)).toBe(false);
    keepReadOnly("/a.md", true);
    expect(opensReadOnly("/a.md", "# A", false)).toBe(true);
  });

  it("opens in reading mode with the setting on (#885)", () => {
    expect(opensReadOnly("/a.md", "# A", true)).toBe(true);
  });

  it("stays editable once reading mode is turned off for it", () => {
    keepReadOnly("/a.md", true);
    keepReadOnly("/a.md", false);
    expect(opensReadOnly("/a.md", "# A", true)).toBe(false);
    expect(opensReadOnly("/b.md", "# B", true)).toBe(true);
    // Turned on again, it is read-only again.
    keepReadOnly("/a.md", true);
    expect(opensReadOnly("/a.md", "# A", true)).toBe(true);
  });

  it("with no text yet opens to be written", () => {
    expect(opensReadOnly("/new.md", "", true)).toBe(false);
    // A save stamps front matter (textus_id) on a new note; that alone is
    // still no text, so the note opens to be written (#885).
    expect(
      opensReadOnly(
        "/new.md",
        "---\ntextus_id: 5f1c9a2e-4b7d-4c8a-9e3f-1a2b3c4d5e6f\n---\n\n",
        true,
      ),
    ).toBe(false);
    expect(
      opensReadOnly(
        "/new.md",
        "---\r\ntextus_id: 5f1c9a2e-4b7d-4c8a-9e3f-1a2b3c4d5e6f\r\n---\r\n",
        true,
      ),
    ).toBe(false);
    // Text under the front matter is text: reading mode as asked.
    expect(
      opensReadOnly(
        "/note.md",
        "---\ntextus_id: 5f1c9a2e-4b7d-4c8a-9e3f-1a2b3c4d5e6f\n---\n\n# Note\n",
        true,
      ),
    ).toBe(true);
  });
});
