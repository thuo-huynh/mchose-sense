import * as S from "@radix-ui/react-switch";
import { cn } from "../../lib/cn";

export function Switch({ className, big, ...props }: S.SwitchProps & { big?: boolean }) {
  return (
    <S.Root
      className={cn(
        "relative shrink-0 rounded-full bg-line-2 transition-colors data-[state=checked]:bg-accent",
        big ? "h-10 w-[72px]" : "h-7 w-12",
        className,
      )}
      {...props}
    >
      <S.Thumb
        className={cn(
          "block rounded-full bg-muted shadow transition-transform data-[state=checked]:bg-white",
          big
            ? "h-8 w-8 translate-x-1 data-[state=checked]:translate-x-9"
            : "h-[22px] w-[22px] translate-x-[3px] data-[state=checked]:translate-x-[23px]",
        )}
      />
    </S.Root>
  );
}
