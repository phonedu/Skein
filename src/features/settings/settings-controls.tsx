import { Checkbox } from "@base-ui/react/checkbox";
import { Select } from "@base-ui/react/select";
import { Switch } from "@base-ui/react/switch";
import { useEffect, useRef, useState } from "react";
import { ChevronIcon } from "../../engine/controls/icons";
import { useSettingsRowLabel } from "./settings-row";
import "./settings-controls.css";

/**
 * The settings dialog's three value controls, Base UI for the
 * behaviour, the board's skin: a select drawn as the board's pill, an
 * opaque iOS-style switch, a tick checkbox. Controlled parts: pages read
 * and write the settings store through `onChange`.
 */

export interface SettingsOption {
  value: string;
  label: string;
}

export function SettingsSelect(props: {
  value: string;
  options: readonly SettingsOption[];
  onChange: (value: string) => void;
}) {
  const labelId = useSettingsRowLabel();
  const trigger = useRef<HTMLButtonElement>(null);
  // The dialog's own box, not just the window: a row near its bottom or
  // right edge otherwise flips and shifts to stay in the window, which
  // still lets the popup spill past the dialog's own edge.
  const [boundary, setBoundary] = useState<Element | undefined>();
  useEffect(() => {
    setBoundary(trigger.current?.closest(".settings-dialog") ?? undefined);
  }, []);
  return (
    <Select.Root
      items={props.options}
      value={props.value}
      onValueChange={(value) => {
        if (typeof value === "string") props.onChange(value);
      }}
    >
      <Select.Trigger
        ref={trigger}
        className="settings-pill"
        aria-labelledby={labelId}
      >
        <Select.Value />
        <Select.Icon className="settings-pill-chev">
          <ChevronIcon />
        </Select.Icon>
      </Select.Trigger>
      <Select.Portal>
        <Select.Positioner
          className="settings-popover-positioner"
          collisionBoundary={boundary}
          collisionPadding={12}
          // The dropdown's default only flips the fallback axis; a row
          // near the dialog's side edge needs the popup slid to fit it
          // too, not just flipped top/bottom.
          collisionAvoidance={{ side: "flip", align: "shift" }}
          // Aligning the picked item with the trigger's text pins the
          // popup to a position of its own, ahead of collision avoidance:
          // a wide option list near the dialog's edge still spilled past
          // it. A plain drop-down (open under the trigger) keeps collision
          // avoidance in charge.
          alignItemWithTrigger={false}
        >
          <Select.Popup className="settings-popover">
            <Select.List>
              {props.options.map((option) => (
                <Select.Item
                  key={option.value}
                  value={option.value}
                  className="settings-popover-item"
                >
                  <Select.ItemText>{option.label}</Select.ItemText>
                </Select.Item>
              ))}
            </Select.List>
          </Select.Popup>
        </Select.Positioner>
      </Select.Portal>
    </Select.Root>
  );
}

export function SettingsSwitch(props: {
  checked: boolean;
  onChange: (checked: boolean) => void;
}) {
  const labelId = useSettingsRowLabel();
  return (
    <Switch.Root
      className={"settings-switch" + (props.checked ? " on" : "")}
      aria-labelledby={labelId}
      checked={props.checked}
      onCheckedChange={(checked) => props.onChange(checked)}
    >
      <Switch.Thumb className="settings-switch-thumb" />
    </Switch.Root>
  );
}

export function SettingsCheckbox(props: {
  checked: boolean;
  onChange: (checked: boolean) => void;
}) {
  const labelId = useSettingsRowLabel();
  return (
    <Checkbox.Root
      className={"settings-check" + (props.checked ? " on" : "")}
      aria-labelledby={labelId}
      checked={props.checked}
      onCheckedChange={(checked) => props.onChange(checked)}
    >
      <Checkbox.Indicator className="settings-check-ind">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path
            d="M5 12.5 10 17.5 19 6.5"
            fill="none"
            stroke="currentColor"
            strokeWidth="2.5"
          />
        </svg>
      </Checkbox.Indicator>
    </Checkbox.Root>
  );
}
