import {
  InfoIcon,
  LightbulbIcon,
  MegaphoneIcon,
  WarningIcon,
  WarningOctagonIcon,
  type Icon,
} from "@phosphor-icons/react";
import type { ReactNode } from "react";

const CALLOUTS: Record<string, { label: string; icon: Icon }> = {
  note: { label: "Note", icon: InfoIcon },
  tip: { label: "Tip", icon: LightbulbIcon },
  important: { label: "Important", icon: MegaphoneIcon },
  warning: { label: "Warning", icon: WarningIcon },
  caution: { label: "Caution", icon: WarningOctagonIcon },
};

interface CalloutProps {
  "data-callout"?: string;
  children?: ReactNode;
}

export function Callout({ "data-callout": kind = "note", children }: CalloutProps) {
  const callout = CALLOUTS[kind];
  if (!callout) return <aside>{children}</aside>;

  const CalloutIcon = callout.icon;
  return (
    <aside className="markdown-callout" data-callout={kind}>
      <p className="markdown-callout-title">
        <CalloutIcon size={18} weight="bold" aria-hidden />
        {callout.label}
      </p>
      {children}
    </aside>
  );
}
