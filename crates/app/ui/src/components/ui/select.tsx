import * as S from "@radix-ui/react-select";
import { cn } from "../../lib/cn";

export type Option = { value: string; label: string };
export type Group = { label: string; options: Option[] };

const item = "cursor-pointer rounded-lg px-3 py-2 outline-none data-[highlighted]:bg-accent-soft data-[state=checked]:font-semibold data-[state=checked]:text-accent-text";

/** A dropdown. Give `options`, or `groups` for a list with headings. */
export function Select({
  value, onChange, options, groups, label, className,
}: { value: string; onChange(v: string): void; options?: Option[]; groups?: Group[]; label?: string; className?: string }) {
  const all = groups ?? [{ label: "", options: options ?? [] }];
  return (
    <S.Root value={value} onValueChange={onChange}>
      <S.Trigger
        aria-label={label}
        className={cn(
          "flex h-10 items-center justify-between gap-3 rounded-xl border border-line-2 bg-card-2 px-3.5 text-[13px] text-text transition-colors hover:border-muted",
          className,
        )}
      >
        <S.Value />
        <S.Icon aria-hidden className="text-muted">▾</S.Icon>
      </S.Trigger>
      <S.Portal>
        <S.Content position="popper" sideOffset={6} className="z-50 max-h-[var(--radix-select-content-available-height)] min-w-[var(--radix-select-trigger-width)] overflow-y-auto rounded-xl border border-line-2 bg-card p-1 text-[13px] text-text shadow-xl">
          <S.Viewport>
            {all.map((g, i) => (
              <S.Group key={g.label || i}>
                {g.label && <S.Label className="px-3 pt-2 pb-1 text-[11px] font-semibold uppercase tracking-wider text-muted">{g.label}</S.Label>}
                {g.options.map((o) => (
                  <S.Item key={o.value} value={o.value} className={item}>
                    <S.ItemText>{o.label}</S.ItemText>
                  </S.Item>
                ))}
              </S.Group>
            ))}
          </S.Viewport>
        </S.Content>
      </S.Portal>
    </S.Root>
  );
}
