import type * as React from "react";
import { cn } from "./cn";

/** A link that leaves the app, in a tab of its own. Long addresses wrap. */
function ExternalLink({ className, children, ...props }: React.ComponentProps<"a">) {
  return (
    <a
      data-slot="external-link"
      target="_blank"
      rel="noopener noreferrer"
      className={cn(
        "rounded-sm break-all text-link underline underline-offset-4 hover:text-primary-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus",
        className,
      )}
      {...props}
    >
      {children}
    </a>
  );
}

export { ExternalLink };
