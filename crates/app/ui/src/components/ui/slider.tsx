import * as S from "@radix-ui/react-slider";
import { cn } from "../../lib/cn";

export function Slider({ className, label, ...props }: S.SliderProps & { label: string }) {
  return (
    <S.Root className={cn("relative flex h-5 w-full touch-none select-none items-center", className)} {...props}>
      <S.Track className="relative h-1.5 grow rounded-full bg-line-2">
        <S.Range className="absolute h-full rounded-full bg-accent" />
      </S.Track>
      <S.Thumb aria-label={label} className="block h-5 w-5 rounded-full border-2 border-accent bg-white shadow" />
    </S.Root>
  );
}
