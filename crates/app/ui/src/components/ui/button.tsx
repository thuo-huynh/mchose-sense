import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";
import { cn } from "../../lib/cn";

const button = cva(
  "inline-flex items-center justify-center gap-2 rounded-xl font-medium transition-colors disabled:opacity-50",
  {
    variants: {
      variant: {
        primary: "bg-accent text-on-accent hover:brightness-110 font-semibold",
        secondary: "bg-card-2 text-text border border-line-2 hover:border-muted",
        ghost: "text-accent-text hover:bg-accent-soft",
      },
      size: { md: "h-11 px-5", sm: "h-9 px-3.5 text-[13px]" },
    },
    defaultVariants: { variant: "secondary", size: "md" },
  },
);

export function Button({
  className, variant, size, asChild, ...props
}: ComponentProps<"button"> & VariantProps<typeof button> & { asChild?: boolean }) {
  const Comp = asChild ? Slot : "button";
  return <Comp className={cn(button({ variant, size }), className)} {...props} />;
}
