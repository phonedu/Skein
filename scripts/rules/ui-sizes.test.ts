import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
const css = readFileSync(
  new URL("../../src/engine/tokens/ui-sizes.css", import.meta.url),
  "utf8",
);
const sheet = (name: string) =>
  readFileSync(join(__dirname, "../../src/engine/tokens", name), "utf8");

/** The values of `--text-*` (and one more property) in one preset's block. */
/** The first px number in a value, under its calc() too. */
function pxOf(value: string | undefined): number {
  return Number.parseFloat(/\d+(?:\.\d+)?px/.exec(value ?? "")?.[0] ?? "0");
}

function preset(blockStart: string): Record<string, string> {
  const from = css.indexOf(blockStart);
  expect(from, `no block starting ${blockStart}`).toBeGreaterThanOrEqual(0);
  const body = css.slice(from, css.indexOf("}", from));
  return Object.fromEntries(
    [...body.matchAll(/(--[\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2]]),
  );
}

/** A token in the rule whose selector list starts with `selector`. */
function token(file: string, selector: string, name: string) {
  const at = [`${selector} {`, `${selector},`]
    .map((s) => file.indexOf(s))
    .filter((i) => i >= 0)
    .sort((a, b) => a - b)[0];
  if (at === undefined) return undefined;
  const block = file.slice(file.indexOf("{", at), file.indexOf("}", at));
  return new RegExp(`${name}:\\s*([^;]+);`).exec(block)?.[1];
}

describe("the interface's type scale", () => {
  it("Medium matches the design boards: 34 / 17 / 15 / 14 / 12", () => {
    const medium = preset(":root {");
    expect(medium["--text-large-title"]).toBe("34px");
    expect(medium["--text-title"]).toBe("17px");
    expect(medium["--text-body"]).toBe("15px");
    expect(medium["--text-list"]).toBe("14px");
    expect(medium["--text-caption"]).toBe("12px");
  });

  it("Small and Large keep one step down and up on the same roles", () => {
    const small = preset(':root[data-ui-size="small"]');
    expect(small["--text-large-title"]).toBe("28px");
    expect(small["--text-title"]).toBe("16px");
    expect(small["--text-body"]).toBe("14px");
    expect(small["--text-list"]).toBe("13px");
    expect(small["--text-caption"]).toBe("11px");
    const large = preset(':root[data-ui-size="large"]');
    expect(large["--text-large-title"]).toBe("40px");
    expect(large["--text-title"]).toBe("20px");
    expect(large["--text-body"]).toBe("17px");
    expect(large["--text-list"]).toBe("15px");
    expect(large["--text-caption"]).toBe("13px");
  });

  it("the window bar row joins the same sheet: 44 Medium, 40 Small, 48 Large", () => {
    expect(preset(":root {")["--window-bar-row"]).toBe("44px");
    expect(preset(':root[data-ui-size="small"]')["--window-bar-row"]).toBe(
      "40px",
    );
    expect(preset(':root[data-ui-size="large"]')["--window-bar-row"]).toBe(
      "48px",
    );
  });

  it("the controls are 34 high (sm 28), the boards' button, one step down at Small", () => {
    const medium = preset(":root {");
    expect(medium["--control-height"]).toBe("34px");
    expect(medium["--control-height-sm"]).toBe("28px");
    expect(medium["--icon-button-s"]).toBe("28px");
    const small = preset(':root[data-ui-size="small"]');
    expect(small["--control-height"]).toBe("30px");
    expect(small["--control-height-sm"]).toBe("24px");
    const large = preset(':root[data-ui-size="large"]');
    expect(large["--control-height"]).toBe("40px");
    expect(large["--control-height-sm"]).toBe("32px");
  });
});

describe("the phone's chrome", () => {
  const phone = sheet("ui-sizes-phone.css");

  it("keeps its first design at every step: the words follow the system, the chrome stays put", () => {
    // One block, no step variants: Interface Size (and the system's text
    // size, when followed) reaches the phone as --ui-text-scale, which the
    // text's calc() lines multiply; the chrome lengths keep 10/11.
    const body = token(
      phone,
      ':root[data-window-chrome="mobile"]',
      "--text-body",
    );
    expect(body).toBe("calc(17px * var(--ui-text-scale, 1))");
    expect(
      token(phone, ':root[data-window-chrome="mobile"]', "--chrome-scale"),
    ).toBe("calc(10 / 11)");
    expect(
      token(phone, ':root[data-window-chrome="mobile"]', "--window-bar-row"),
    ).toBe("48px");
    expect(
      /\[data-ui-size="(?:small|large|xlarge|xxlarge)"\]/.test(phone),
    ).toBe(false);
  });
});

describe("a tablet's two larger steps", () => {
  it("keeps the bar at Large's row", () => {
    const css = sheet("ui-sizes.css");
    for (const size of ["xlarge", "xxlarge"])
      expect(
        token(
          css,
          `:root[data-ui-size="${size}"]:not([data-window-chrome="mobile"])`,
          "--window-bar-row",
        ),
      ).toBe("48px");
  });
});

describe("the smallest step on a touch screen", () => {
  // 11pt is the least iOS draws text at; measured in the running app, the
  // smallest interface text on a phone is 13px and on an iPad 12px.
  it("keeps every text role at 11px or more", () => {
    const phone = sheet("ui-sizes-phone.css");
    // The fork's phone keeps its first design (one step under the
    // desktop's), its words following the system's size instead of a step.
    const small = `:root[data-window-chrome="mobile"]`;
    for (const role of ["caption", "footnote", "secondary", "body"])
      expect(
        pxOf(token(phone, small, `--text-${role}`)),
      ).toBeGreaterThanOrEqual(11);
    const css = sheet("ui-sizes.css");
    const tablet = `:root[data-ui-size="small"]:not([data-window-chrome="mobile"])`;
    for (const role of ["caption", "list", "body"])
      expect(pxOf(token(css, tablet, `--text-${role}`))).toBeGreaterThanOrEqual(
        11,
      );
  });
});
