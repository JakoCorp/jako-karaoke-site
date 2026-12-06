import type { Icon } from "@phosphor-icons/react";
import type { ReactNode } from "react";

interface Props {
  title: string;
  icon: Icon;
  /** The `li` rows of the list. */
  children: ReactNode;
}

/** A titled list in the left rail of the gallery. */
export function RailGroup({ title, icon: GroupIcon, children }: Props) {
  return (
    <section>
      <h2 className="gallery-rail-heading">
        <GroupIcon size={14} aria-hidden="true" />
        {title}
      </h2>
      <ul>{children}</ul>
    </section>
  );
}
