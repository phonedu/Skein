import { listMove } from "./list-keys";
import { useFitSteps } from "./fit-steps";
import {
  useCallback,
  useRef,
  type CSSProperties,
  type KeyboardEvent,
  type ReactNode,
} from "react";

const FIT_EQUAL = ["unequal", "tight"] as const;
const FIT = ["tight"] as const;
const FIT_EQUAL_COMPACT = [...FIT_EQUAL, "icon"] as const;
const FIT_COMPACT = [...FIT, "icon"] as const;

/**
 * One of a few choices side by side (components.css .tx-segmented), one
 * tab stop, the arrows moving between them as they choose. `tabs` switch
 * what shows below; a `choice` is a value (radios). An option with an icon
 * shows only the icon, its label its name - unless `compact`, which keeps
 * the label until the row runs out of room entirely, then falls back to
 * the icon (every option needs one) instead of a cut label. `equal`:
 * segments of one width, a thumb sliding between them, so nothing is
 * measured.
 */
export function Segmented<T extends string>({
  options,
  value,
  onChange,
  label,
  kind = "tabs",
  equal = false,
  compact = false,
  className,
}: {
  options: readonly { id: T; label: string; icon?: ReactNode }[];
  value: T;
  onChange: (id: T) => void;
  /** What the choice is about, for a screen reader. */
  label: string;
  kind?: "tabs" | "choice";
  equal?: boolean;
  /** A narrow column's fallback: label-first, icon only as a last step. */
  compact?: boolean;
  className?: string;
}) {
  const row = useRef<HTMLDivElement>(null);
  // `equal`'s grid columns absorb a narrow row by shrinking (min-width: 0):
  // the row itself never overflows, so a cut label needs its own check -
  // the scrollWidth test the step above runs would otherwise never fire.
  const labelsWhole = useCallback(() => {
    const labels =
      row.current?.querySelectorAll<HTMLElement>(".tx-segment-label");
    if (!labels) return true;
    for (const el of labels)
      if (el.scrollWidth > el.clientWidth + 1) return false;
    return true;
  }, []);
  // Too narrow for equal segments: each its own width, then less padding,
  // then labels cut - or, compact, folded to the icon before they are.
  useFitSteps(
    row,
    equal
      ? compact
        ? FIT_EQUAL_COMPACT
        : FIT_EQUAL
      : compact
        ? FIT_COMPACT
        : FIT,
    labelsWhole,
  );
  const at = options.findIndex((o) => o.id === value);
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    // From the segment the keys are on, which the last press moved the
    // focus to: the owner may commit its change after this press (a fade
    // does), so `value` can still be the one before.
    const on = (e.target as HTMLElement).closest<HTMLElement>("[data-segment]")
      ?.dataset.segment;
    const from = options.findIndex((o) => o.id === on);
    const moved = listMove(
      e.key,
      from < 0 ? at : from,
      options.length,
      true,
      "row",
    );
    if (moved === null) return;
    e.preventDefault();
    const next = options[moved];
    onChange(next.id);
    row.current
      ?.querySelector<HTMLElement>(`[data-segment="${next.id}"]`)
      ?.focus();
  };
  const tabs = kind === "tabs";
  const style = equal
    ? ({
        "--segment-count": options.length,
        "--segment-at": Math.max(at, 0),
      } as CSSProperties)
    : undefined;
  return (
    <div
      ref={row}
      className={["tx-segmented", equal && "is-equal", className]
        .filter(Boolean)
        .join(" ")}
      style={style}
      role={tabs ? "tablist" : "radiogroup"}
      aria-label={label}
      onKeyDown={onKeyDown}
    >
      {options.map((option) => {
        const on = option.id === value;
        // Compact: the icon rides along for the "icon" fit step to show,
        // the label still what is drawn until then.
        const iconOnly = option.icon && !compact;
        return (
          <button
            key={option.id}
            type="button"
            role={tabs ? "tab" : "radio"}
            className={iconOnly ? "tx-segment is-icon" : "tx-segment"}
            data-segment={option.id}
            aria-selected={tabs ? on : undefined}
            aria-checked={tabs ? undefined : on}
            aria-label={option.icon ? option.label : undefined}
            tabIndex={on ? 0 : -1}
            onClick={() => {
              if (!on) onChange(option.id);
            }}
          >
            {iconOnly ? (
              option.icon
            ) : compact && option.icon ? (
              <>
                <span className="tx-segment-icon" aria-hidden="true">
                  {option.icon}
                </span>
                <span className="tx-segment-label">{option.label}</span>
              </>
            ) : (
              <span className="tx-segment-label">{option.label}</span>
            )}
          </button>
        );
      })}
    </div>
  );
}
