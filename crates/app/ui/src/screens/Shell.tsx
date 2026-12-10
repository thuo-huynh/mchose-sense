import { Logo, Minimize, Power } from "../components/icons";
import { cn } from "../lib/cn";
import { useApp } from "../state";
import { Page } from "./Page";

const round =
  "flex h-10 w-10 items-center justify-center rounded-full border border-line bg-card/70 text-sub backdrop-blur transition-colors hover:border-line-2 hover:text-text";

/** The top of the window: drag it to move the window. */
function TitleBar() {
  const { backend } = useApp();
  return (
    <header data-tauri-drag-region className="flex h-16 shrink-0 items-center justify-between px-5">
      <div data-tauri-drag-region className="flex items-center gap-2">
        <span className="flex h-[22px] w-[22px] items-center justify-center rounded-[7px] bg-accent text-on-accent"><Logo /></span>
        <span data-tauri-drag-region className="font-display text-[15px] font-semibold">mchose-sense</span>
      </div>
      <div className="flex gap-2">
        <button aria-label="Thu nhỏ" title="Thu nhỏ" className={round} onClick={() => backend.window("minimize")}>
          <Minimize />
        </button>
        <button
          aria-label="Đóng"
          title="Đóng"
          className={cn(round, "hover:border-[#c42b1c] hover:bg-[#c42b1c] hover:text-white")}
          onClick={() => backend.window("close")}
        >
          <Power />
        </button>
      </div>
    </header>
  );
}

export function Shell() {
  return (
    <div className="relative flex h-full flex-col">
      <div aria-hidden className="glow pointer-events-none absolute inset-x-0 top-0 h-[460px]" />
      <div className="relative z-10">
        <TitleBar />
      </div>
      <main className="relative min-h-0 flex-1 overflow-y-auto px-5 pb-8">
        <Page />
      </main>
    </div>
  );
}
