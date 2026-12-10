import * as R from "@radix-ui/react-radio-group";
import { cn } from "../../lib/cn";

/** A small row of choices, such as Light / Dark. `wide` stretches it across its row. */
export function Segmented<V extends string>({
  label, value, options, onChange, wide,
}: { label: string; value: V; options: { value: V; label: string }[]; onChange(v: V): void; wide?: boolean }) {
  return (
    <R.Root
      aria-label={label}
      value={value}
      onValueChange={(v) => onChange(v as V)}
      orientation="horizontal"
      className={cn("flex rounded-xl border border-line bg-bg p-[3px]", wide && "w-full")}
    >
      {options.map((o) => (
        <R.Item
          key={o.value}
          value={o.value}
          className={cn(
            "h-8 rounded-[9px] px-3.5 text-[13px] text-muted transition-colors hover:text-text",
            "data-[state=checked]:bg-accent data-[state=checked]:font-semibold data-[state=checked]:text-on-accent",
            wide && "flex-1 px-1",
          )}
        >
          {o.label}
        </R.Item>
      ))}
    </R.Root>
  );
}
