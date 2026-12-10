import {
  COMPLETION_TONES,
  REVISION_DISPLAYS,
  type CompletionTone,
  type GrammarStrictness,
  type ProxyType,
  type RevisionDisplay,
  type AiChangeMode,
} from "../../prefs/SettingsContext";
import {
  marginViewBlocked,
  revisionDisplayName,
} from "../../ai/revision/revision-display";
import type { TextKey } from "../../i18n/strings";
import { SettingRow, ToggleRow, VERBATIM_INPUT } from "./controls";
import { useSearchServiceStatus } from "./search-service";
import { SearchServiceSection } from "./search-service";
import { WritingConventionsRow } from "./skills";
import { Select } from "../../engine/controls/Select";
import {
  TEXTUS_SOURCE,
  useInlineSources,
} from "../../ai/writing/inline-sources";
import type { SettingsPageProps } from "../pages/types";
import type { GroupShell } from "./group-shell";

/**
 * Writing assist's sections, shared by the iPad sheet and the new dialog:
 * the chat, writing assistance, research writing, then the web search
 * service and the network. Only the group shell around them differs.
 */
export function ChatSections({
  t,
  settings,
  setSettings,
  phone,
  marginAvailable,
  Group,
}: Pick<
  SettingsPageProps,
  "t" | "settings" | "setSettings" | "phone" | "marginAvailable"
> & { Group: GroupShell }) {
  const sources = useInlineSources();
  const searchStatus = useSearchServiceStatus();
  return (
    <>
      <Group title={t.aiAskLabel}>
        <ToggleRow
          label={t.aiAskToggleLabel}
          checked={settings.enableAskAi}
          onChange={(v) => setSettings({ enableAskAi: v })}
        />
        {settings.enableAskAi && (
          <>
            <SettingRow label={t.aiChangeModeLabel} help={t.aiChangeModeHint}>
              <Select
                className="settings-select"
                aria-label={t.aiChangeModeLabel}
                value={settings.aiChangeMode}
                onChange={(e) =>
                  setSettings({
                    aiChangeMode: e.target.value as AiChangeMode,
                  })
                }
              >
                <option value="revision">{t.aiChangeModeRevision}</option>
                <option value="direct">{t.aiChangeModeDirect}</option>
              </Select>
            </SettingRow>
            <SettingRow label={t.revisionDisplayLabel}>
              <Select
                className="settings-select"
                aria-label={t.revisionDisplayLabel}
                value={settings.revisionDisplay}
                onChange={(e) =>
                  setSettings({
                    revisionDisplay: e.target.value as RevisionDisplay,
                  })
                }
              >
                {REVISION_DISPLAYS.map((mode) => (
                  <option
                    key={mode}
                    value={mode}
                    disabled={marginViewBlocked(mode, {
                      phone,
                      marginAvailable,
                    })}
                  >
                    {revisionDisplayName(t, mode)}
                  </option>
                ))}
              </Select>
            </SettingRow>
            <ToggleRow
              label={t.researchSubHelpersLabel}
              help={t.researchSubHelpersHint}
              checked={settings.researchSubHelpers}
              onChange={(v) => setSettings({ researchSubHelpers: v })}
            />
            <ToggleRow
              label={t.researchCheckClaimsLabel}
              help={t.researchCheckClaimsHint}
              checked={settings.researchCheckClaims}
              onChange={(v) => setSettings({ researchCheckClaims: v })}
            />
          </>
        )}
      </Group>

      <Group title={t.writingFeaturesLabel}>
        <ToggleRow
          label={t.aiCompletionLabel}
          checked={settings.enableCompletion}
          onChange={(v) => setSettings({ enableCompletion: v })}
        />
        {settings.enableCompletion &&
          (sources.length > 0 ||
            settings.completionSource !== TEXTUS_SOURCE) && (
            <SettingRow label={t.completionSourceLabel}>
              <Select
                className="settings-select"
                aria-label={t.completionSourceLabel}
                value={settings.completionSource}
                onChange={(e) =>
                  setSettings({ completionSource: e.target.value })
                }
              >
                <option value={TEXTUS_SOURCE}>Textus AI</option>
                {sources.map((source) => (
                  <option key={source.key} value={source.key}>
                    {source.label}
                  </option>
                ))}
                {/* A plugin's source that is off now: kept, and nothing
                    offered, until another is picked. */}
                {settings.completionSource !== TEXTUS_SOURCE &&
                  !sources.some((s) => s.key === settings.completionSource) && (
                    <option value={settings.completionSource} disabled>
                      {settings.completionSource.split("#")[0]}
                    </option>
                  )}
              </Select>
            </SettingRow>
          )}
        {settings.enableCompletion && (
          <SettingRow label={t.completionToneLabel}>
            <Select
              className="settings-select"
              aria-label={t.completionToneLabel}
              value={settings.completionTone}
              onChange={(e) =>
                setSettings({
                  completionTone: e.target.value as CompletionTone,
                })
              }
            >
              {COMPLETION_TONES.map((tone) => (
                <option key={tone} value={tone}>
                  {t[`completionTone_${tone}` as TextKey]}
                </option>
              ))}
            </Select>
          </SettingRow>
        )}
        <ToggleRow
          label={t.aiGrammarLabel}
          checked={settings.enableGrammarCheck}
          onChange={(v) => setSettings({ enableGrammarCheck: v })}
        />
        {settings.enableGrammarCheck && (
          <SettingRow label={t.grammarStrictnessLabel}>
            <Select
              className="settings-select"
              aria-label={t.grammarStrictnessLabel}
              value={settings.grammarStrictness}
              onChange={(e) =>
                setSettings({
                  grammarStrictness: e.target.value as GrammarStrictness,
                })
              }
            >
              <option value="typos">{t.grammarStrictnessTypos}</option>
              <option value="standard">{t.grammarStrictnessStandard}</option>
              <option value="strict">{t.grammarStrictnessStrict}</option>
            </Select>
          </SettingRow>
        )}
        <WritingConventionsRow t={t} />
      </Group>

      <Group title={t.netGroup}>
        {settings.enableAskAi && searchStatus && (
          <SearchServiceSection t={t} status={searchStatus} />
        )}
        <SettingRow label={t.proxyLabel} help={t.proxyAuthHelp}>
          <Select
            className="settings-select"
            aria-label={t.proxyLabel}
            value={settings.proxyType}
            onChange={(e) =>
              setSettings({ proxyType: e.target.value as ProxyType })
            }
          >
            <option value="system">{t.proxyTypeSystem}</option>
            <option value="direct">{t.proxyTypeNone}</option>
            <option value="http">HTTP</option>
            <option value="https">HTTPS</option>
            <option value="socks5">SOCKS5</option>
          </Select>
        </SettingRow>
        {settings.proxyType !== "direct" && (
          <>
            <div className="settings-proxy-row">
              <input
                type="text"
                inputMode="url"
                {...VERBATIM_INPUT}
                className="tx-input settings-text-input settings-proxy-host"
                placeholder={t.proxyHostPlaceholder}
                aria-label={t.proxyHostPlaceholder}
                value={settings.proxyHost}
                onChange={(e) => setSettings({ proxyHost: e.target.value })}
              />
              <input
                type="text"
                inputMode="numeric"
                {...VERBATIM_INPUT}
                className="tx-input settings-text-input settings-proxy-port"
                placeholder={t.proxyPortPlaceholder}
                aria-label={t.proxyPortPlaceholder}
                value={settings.proxyPort}
                onChange={(e) => setSettings({ proxyPort: e.target.value })}
              />
            </div>
            <div className="settings-proxy-row">
              <input
                type="text"
                {...VERBATIM_INPUT}
                autoComplete="off"
                className="tx-input settings-text-input settings-proxy-host"
                placeholder={t.proxyUserPlaceholder}
                aria-label={t.proxyUserPlaceholder}
                value={settings.proxyUsername}
                onChange={(e) => setSettings({ proxyUsername: e.target.value })}
              />
              <input
                type="password"
                {...VERBATIM_INPUT}
                autoComplete="off"
                className="tx-input settings-text-input settings-proxy-host"
                placeholder={t.proxyPasswordPlaceholder}
                aria-label={t.proxyPasswordPlaceholder}
                value={settings.proxyPassword}
                onChange={(e) => setSettings({ proxyPassword: e.target.value })}
              />
            </div>
          </>
        )}
      </Group>
    </>
  );
}
