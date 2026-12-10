#!/usr/bin/env node
// Fails on code copied instead of shared: a run of 80 tokens or more found
// twice in src/ or src-tauri/src/ (jscpd), tests, tables and generated
// files aside. The copies there today are listed; they may go, not grow.
// `--list` prints every copy found and exits 0.
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

const IGNORE = [
  "**/*.test.ts",
  "**/*.test.tsx",
  "**/tests.rs",
  "**/tests/**",
  "**/*_tests.rs",
  "**/live_eval/**",
  "src/i18n/locales/**",
  "src/platform/bindings/**",
  "src/dev/**",
  "**/node_modules/**",
];

/** Copies there today, as "a | b" (sorted, from src/ or src-tauri/src/):
 *  how many each pair of files has. */
const COPIES_NOW = {
  "editor/marks/enclosure-moves.ts | editor/marks/enclosure-moves.ts": 1,
  // The iPhone's legacy settings pages keep their own copies of the shared
  // sections until PH21 retires them.
  "settings/pages/ShortcutsPage.tsx | settings/sections/shortcuts.tsx": 1,
  "settings/pages/SkillsPage.tsx | settings/sections/memory.tsx": 1,
  "settings/pages/ChatWritingPage.tsx | settings/sections/chat.tsx": 2,
  // The fork's sync store splits admin and ops; the shared step is next.
  "sync/store_admin.rs | sync/store_ops.rs": 2,
};

const out = mkdtempSync(join(tmpdir(), "textus-jscpd-"));
let report;
try {
  // Windows cannot spawn the .bin shell script directly; its .cmd needs a shell.
  const windows = process.platform === "win32";
  execFileSync(
    join(
      root,
      windows ? "node_modules/.bin/jscpd.cmd" : "node_modules/.bin/jscpd",
    ),
    [
      "src",
      "src-tauri/src",
      "--format",
      "typescript,tsx,rust",
      "--min-tokens",
      "80",
      "--ignore",
      IGNORE.join(","),
      "--reporters",
      "json",
      "--output",
      out,
      "--silent",
    ],
    { cwd: root, stdio: ["ignore", "ignore", "inherit"], shell: windows },
  );
  report = JSON.parse(readFileSync(join(out, "jscpd-report.json"), "utf8"));
} finally {
  rmSync(out, { recursive: true, force: true });
}

const found = {};
for (const d of report.duplicates) {
  // jscpd names files with the host separator; the baseline lists them
  // with "/" wherever it was written.
  const name = (f) => f.name.replaceAll("\\", "/");
  const at = (f) => `${name(f)}:${f.start}`;
  const key = [name(d.firstFile), name(d.secondFile)].sort().join(" | ");
  (found[key] ??= []).push(`${at(d.firstFile)} and ${at(d.secondFile)}`);
}

if (process.argv.includes("--list")) {
  for (const [key, places] of Object.entries(found).sort())
    console.log(`"${key}": ${places.length},  // ${places.join("; ")}`);
  process.exit(0);
}

const problems = [];
for (const [key, places] of Object.entries(found)) {
  const allowed = COPIES_NOW[key] ?? 0;
  if (places.length > allowed)
    problems.push(
      `copied code: ${places.join("; ")} - share it (a function, a table, a component) instead`,
    );
}
for (const [key, allowed] of Object.entries(COPIES_NOW))
  if ((found[key]?.length ?? 0) < allowed)
    problems.push(
      `${key}: fewer copies than listed - lower or remove its entry in scripts/check-duplicates.mjs`,
    );

if (problems.length > 0) {
  console.error(problems.join("\n"));
  process.exit(1);
}
console.log(`duplicates: ${report.duplicates.length} known copies, none new`);
