import type { ComponentType } from "react";
import type { Strings } from "../i18n/strings";
import {
  canExportPdf,
  canExportWithPandoc,
  canRunExternalAgents,
  hasTextusAi,
  isMobileApp,
} from "../platform/capabilities";
import { lucide } from "../engine/controls/icons";
import {
  Brain,
  Cloud,
  Cpu,
  FileDown,
  Image,
  Info,
  Keyboard,
  MessageSquare,
  Palette,
  PenLine,
  Puzzle,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  SunMoon,
  SwatchBook,
  Type,
  Wrench,
} from "lucide-react";
import type { SettingsPageProps } from "./pages/types";
import { isPhoneLayout } from "../platform/phone-layout";

const NAV_ICON = 17;

/** A Settings page: its id, its name in the list, its icon (a page of its
 *  own's), the group it is listed under (Appearance's, Editing's, Textus
 *  AI's), whether this platform shows it, and its component. Plugins add
 *  theirs the same way. */
export interface SettingsPageDef {
  id: string;
  label: (t: Strings) => string;
  Icon?: ComponentType<{ className?: string }>;
  group?: SettingsGroupId;
  /** Left out where it means nothing (Shortcuts on a phone). */
  available?: () => boolean;
  /** A plugin's page; the built-in ones' are builtin-pages.tsx's, loaded
   *  with Settings, not at startup. */
  Page?: ComponentType<SettingsPageProps>;
}

export type SettingsGroupId = "look" | "edit" | "ai";

/** The groups pages are listed under: a name and an icon, folded until
 *  opened. */
export const SETTINGS_GROUPS: Record<
  SettingsGroupId,
  { label: (t: Strings) => string; Icon: ComponentType<{ className?: string }> }
> = {
  look: { label: (t) => t.navAppearance, Icon: lucide(Palette, NAV_ICON) },
  edit: { label: (t) => t.navEditing, Icon: lucide(PenLine, NAV_ICON) },
  ai: { label: (t) => t.navAi, Icon: lucide(Sparkles, NAV_ICON) },
};

const ai = () => hasTextusAi;

const BUILT_IN: SettingsPageDef[] = [
  {
    id: "general",
    label: (t) => t.navGeneral,
    Icon: lucide(SlidersHorizontal, NAV_ICON),
  },
  {
    id: "look-basic",
    group: "look",
    // The word General's own first group uses: one name for it everywhere.
    label: (t) => t.generalBasicsLabel,
    Icon: lucide(SunMoon, NAV_ICON),
  },
  {
    id: "look-themes",
    group: "look",
    label: (t) => t.extensionsTabThemes,
    Icon: lucide(SwatchBook, NAV_ICON),
  },
  // Plugins, themes and skills, then sync: what the app can do and how it
  // reaches the library, ahead of the pages that tune how it writes.
  {
    id: "extensions",
    label: (t) => t.navExtensions,
    Icon: lucide(Puzzle, NAV_ICON),
  },
  {
    id: "sync",
    label: (t) => t.navSync,
    Icon: lucide(Cloud, NAV_ICON),
  },
  {
    id: "models",
    group: "ai",
    available: ai,
    label: (t) => t.navProvidersModels,
    Icon: lucide(Cpu, NAV_ICON),
  },
  {
    id: "chat",
    group: "ai",
    available: ai,
    label: (t) => t.navChatWriting,
    Icon: lucide(MessageSquare, NAV_ICON),
  },
  {
    id: "memory",
    group: "ai",
    available: ai,
    label: (t) => t.navMemoryProjects,
    Icon: lucide(Brain, NAV_ICON),
  },
  {
    id: "skills",
    group: "ai",
    available: ai,
    label: (t) => t.navSkills,
    Icon: lucide(Sparkles, NAV_ICON),
  },
  // MCP servers and external agents run on the desktop only.
  {
    id: "mcp",
    group: "ai",
    available: () => hasTextusAi && !isMobileApp && canRunExternalAgents,
    label: (t) => t.navExternalTools,
    Icon: lucide(Wrench, NAV_ICON),
  },
  {
    id: "edit-text",
    group: "edit",
    label: (t) => t.navEditText,
    Icon: lucide(Type, NAV_ICON),
  },
  {
    id: "edit-img",
    group: "edit",
    label: (t) => t.navEditImages,
    Icon: lucide(Image, NAV_ICON),
  },
  {
    id: "edit-export",
    group: "edit",
    // Its PDF and Pandoc exports are the desktop's.
    available: () => canExportPdf || canExportWithPandoc,
    label: (t) => t.menuExport,
    Icon: lucide(FileDown, NAV_ICON),
  },
  {
    id: "shortcuts",
    label: (t) => t.navShortcuts,
    Icon: lucide(Keyboard, NAV_ICON),
    // A phone has no keyboard to bind shortcuts on; a tablet may.
    available: () => !isPhoneLayout(),
  },
  {
    id: "privacy",
    label: (t) => t.navPrivacyData,
    Icon: lucide(ShieldCheck, NAV_ICON),
  },
  {
    id: "about",
    label: (t) => t.navAbout,
    Icon: lucide(Info, NAV_ICON),
  },
];

const added: SettingsPageDef[] = [];

/** Adds a page after the built-in ones; the returned function takes it
 *  away again. An id already taken is refused. */
export function registerSettingsPage(page: SettingsPageDef): () => void {
  if (settingsPages().some((p) => p.id === page.id))
    throw new Error(`A Settings page "${page.id}" is already registered.`);
  added.push(page);
  return () => {
    const at = added.indexOf(page);
    if (at >= 0) added.splice(at, 1);
  };
}

export function settingsPages(): SettingsPageDef[] {
  return [...BUILT_IN, ...added].filter((p) => p.available?.() ?? true);
}

/** Where a page is, as a result in the search names it: its group, then
 *  its own name ("Appearance › Basics"). */
export function pageTrail(page: SettingsPageDef, t: Strings): string {
  const group = page.group && SETTINGS_GROUPS[page.group].label(t);
  return group ? `${group} › ${page.label(t)}` : page.label(t);
}

export function settingsPage(id: string): SettingsPageDef | undefined {
  return settingsPages().find((p) => p.id === id);
}

/** Pages in runs, as a phone lists them: a group's pages together under
 *  its name, and the pages around them in runs of their own. */
export interface SettingsSection {
  group?: SettingsGroupId;
  pages: SettingsPageDef[];
}

export function settingsSections(pages: SettingsPageDef[]): SettingsSection[] {
  const sections: SettingsSection[] = [];
  for (const page of pages) {
    const last = sections[sections.length - 1];
    if (last && last.group === page.group) last.pages.push(page);
    else sections.push({ group: page.group, pages: [page] });
  }
  return sections;
}
