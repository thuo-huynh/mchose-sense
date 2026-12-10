// The whole window on one page: the mouse at the top, then every control in cards below.
// Every change is written to the mouse on its own once the user stops adjusting.
import { motion } from "motion/react";
import { useEffect, useState, type ReactNode } from "react";
import type { ButtonAction, ButtonId, Lod, SensorFlag, Status } from "../bridge";
import { Card } from "../components/ui/card";
import { Switch } from "../components/ui/switch";
import { Slider } from "../components/ui/slider";
import { Select, type Group } from "../components/ui/select";
import { Segmented } from "../components/ui/segmented";
import { Button } from "../components/ui/button";
import { cn } from "../lib/cn";
import { useApp, type Theme } from "../state";

function Section({ title, aside, children }: { title: string; aside?: ReactNode; children: ReactNode }) {
  return (
    <Card className="flex flex-col gap-3.5 rounded-[22px] px-5 py-[18px]">
      <div className="flex items-baseline justify-between gap-3">
        <h2 className="font-display text-[17px] font-semibold">{title}</h2>
        {aside}
      </div>
      {children}
    </Card>
  );
}

function Row({ title, sub, children, last, stacked }: { title: ReactNode; sub?: string; children: ReactNode; last?: boolean; stacked?: boolean }) {
  return (
    <div className={cn("flex gap-4 py-3", stacked ? "flex-col gap-2.5" : "items-center", !last && "border-b border-line")}>
      <div className="min-w-0 flex-1">
        <div className="font-medium leading-snug">{title}</div>
        {sub && <div className="mt-0.5 text-xs leading-snug text-muted">{sub}</div>}
      </div>
      {children}
    </div>
  );
}

function Chip({ children }: { children: ReactNode }) {
  return (
    <span className="inline-flex h-7 items-center gap-1.5 rounded-full border border-line-2 bg-card/60 px-3 text-xs font-medium text-sub backdrop-blur">
      {children}
    </span>
  );
}

const Dot = ({ className }: { className?: string }) => <span aria-hidden className={cn("h-2 w-2 rounded-full", className)} />;

// ---- The mouse ------------------------------------------------------------------------------

const BUTTONS: { id: ButtonId; name: string; at: [number, number] }[] = [
  // Where each button sits on the photo, in percent of its width and height.
  { id: "left", name: "Nút trái", at: [28.6, 18.8] },
  { id: "right", name: "Nút phải", at: [71, 18.8] },
  { id: "middle", name: "Nút giữa (con lăn)", at: [53.8, 24.9] },
  { id: "forward", name: "Nút hông trước", at: [2, 38.4] },
  { id: "back", name: "Nút hông sau", at: [4, 51.6] },
];

function Badge({ n, lit }: { n: number; lit?: boolean }) {
  return (
    <span
      aria-hidden
      className={cn(
        "flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-[11px] font-bold transition-all",
        lit ? "scale-110 bg-accent text-on-accent shadow-[0_0_0_4px_color-mix(in_oklab,var(--accent)_30%,transparent)]" : "bg-accent-soft text-accent-text",
      )}
    >
      {n}
    </span>
  );
}

function statusLine(status: Status, connected: boolean): [string, string] | null {
  switch (status) {
    case "pending": return ["Đang ghi vào chuột…", "text-muted"];
    case "saved": return ["Đã lưu vào chuột", "text-ok"];
    case "notCaptured": return ["Chưa ghi vào chuột được: giao thức của chuột chưa được capture", "text-warn"];
    case "noPermission": return ["Không có quyền mở chuột (Linux: xem 99-mchose.rules)", "text-bad"];
    case "failed": return ["Ghi vào chuột thất bại", "text-bad"];
    default: return connected ? null : ["Cắm chuột hoặc receiver rồi mở lại app. Trong lúc chờ bạn vẫn chỉnh thử được.", "text-muted"];
  }
}

function Hero({ lit, onPick }: { lit: ButtonId | null; onPick(b: ButtonId): void }) {
  const { s } = useApp();
  const t = s.settings;
  const line = statusLine(s.status, s.connected);
  return (
    <section aria-label={s.model.name} className="flex flex-col items-center gap-3 pt-1 pb-2 text-center">
      <motion.div
        initial={{ opacity: 0, scale: 0.94 }}
        animate={{ opacity: 1, scale: 1 }}
        transition={{ duration: 0.4, ease: "easeOut" }}
        className="relative h-[250px] w-[128px]"
      >
        <img
          src={`/${s.model.image}`}
          alt={`MCHOSE ${s.model.name}`}
          draggable={false}
          className="h-full w-full object-contain drop-shadow-[0_18px_30px_rgba(0,0,0,0.35)]"
        />
        {BUTTONS.map((b, i) => (
          <button
            key={b.id}
            aria-label={b.name}
            title={b.name}
            onClick={() => onPick(b.id)}
            className="absolute -translate-x-1/2 -translate-y-1/2"
            style={{ left: `${b.at[0]}%`, top: `${b.at[1]}%` }}
          >
            <Badge n={i + 1} lit={lit === b.id} />
          </button>
        ))}
      </motion.div>
      <div>
        <div className="text-[11px] font-semibold uppercase tracking-[0.2em] text-muted">MCHOSE</div>
        <h1 className="font-display text-[28px] font-bold tracking-tight">{s.model.name}</h1>
      </div>
      <div className="flex flex-wrap items-center justify-center gap-1.5">
        <Chip>
          <Dot className={s.connected ? "bg-ok" : "bg-warn"} />
          {s.connected ? "Đã kết nối" : "Chưa kết nối"}
        </Chip>
        <Chip>{t.dpi_stages[t.active_stage]} DPI</Chip>
        <Chip>{t.polling_hz} Hz</Chip>
      </div>
      {line && <p aria-live="polite" className={cn("max-w-[340px] text-xs leading-snug", line[1])}>{line[0]}</p>}
    </section>
  );
}

// ---- Buttons --------------------------------------------------------------------------------

const ACTION_GROUPS: { label: string; items: [ButtonAction, string][] }[] = [
  { label: "Chuột", items: [
    [{ type: "left_click" }, "Click trái"], [{ type: "right_click" }, "Click phải"], [{ type: "middle_click" }, "Click giữa"],
    [{ type: "forward" }, "Tiến (Forward)"], [{ type: "back" }, "Lùi (Back)"],
    [{ type: "scroll_up" }, "Cuộn lên"], [{ type: "scroll_down" }, "Cuộn xuống"],
  ] },
  { label: "DPI", items: [
    [{ type: "dpi_up" }, "Tăng DPI"], [{ type: "dpi_down" }, "Giảm DPI"], [{ type: "dpi_cycle" }, "Chuyển vòng DPI"],
    [{ type: "dpi_sniper" }, "Giữ để hạ DPI (Sniper)"],
  ] },
  { label: "Đa phương tiện", items: [
    [{ type: "play_pause" }, "Phát / Dừng"], [{ type: "mute" }, "Tắt tiếng"], [{ type: "volume_up" }, "Tăng âm lượng"],
    [{ type: "volume_down" }, "Giảm âm lượng"], [{ type: "next_track" }, "Bài tiếp"], [{ type: "prev_track" }, "Bài trước"],
  ] },
  { label: "Phím tắt", items: [
    [{ type: "key", combo: { ctrl: true, shift: false, alt: false, meta: false, key: "C" } }, "Ctrl+C (Sao chép)"],
    [{ type: "key", combo: { ctrl: true, shift: false, alt: false, meta: false, key: "V" } }, "Ctrl+V (Dán)"],
  ] },
  { label: "Khác", items: [[{ type: "disabled" }, "Tắt nút này"]] },
];

const keyOf = (a: ButtonAction) => (a.type === "key" ? `key:${a.combo.ctrl ? "ctrl+" : ""}${a.combo.key}` : a.type);
const ACTIONS = new Map(ACTION_GROUPS.flatMap((g) => g.items.map(([a]) => [keyOf(a), a] as const)));
const GROUPS: Group[] = ACTION_GROUPS.map((g) => ({ label: g.label, options: g.items.map(([a, label]) => ({ value: keyOf(a), label })) }));

function Buttons({ lit, setLit }: { lit: ButtonId | null; setLit(b: ButtonId | null): void }) {
  const { s, act } = useApp();
  return (
    <Section title="Nút bấm" aside={<span className="text-xs text-muted">Số trên ảnh ứng với từng nút</span>}>
      <div>
        {BUTTONS.map((b, i) => {
          const current = s.settings.buttons[b.id] ?? { type: "disabled" };
          return (
            <div key={b.id} id={`button-${b.id}`} onMouseEnter={() => setLit(b.id)} onMouseLeave={() => setLit(null)}>
              <Row title={<span className="flex items-center gap-2.5"><Badge n={i + 1} lit={lit === b.id} />{b.name}</span>} last={i === BUTTONS.length - 1}>
                <Select
                  label={b.name}
                  className="w-[190px]"
                  value={keyOf(current)}
                  groups={GROUPS}
                  onChange={(v) => {
                    const action = ACTIONS.get(v);
                    if (action) act({ type: "assignButton", button: b.id, action });
                  }}
                />
              </Row>
            </div>
          );
        })}
      </div>
    </Section>
  );
}

// ---- DPI ------------------------------------------------------------------------------------

const STAGE_COLORS = ["#e5484d", "#5b8cff", "#30a46c", "#f5a524", "#8e5be0"];
const PRESETS = [400, 800, 1600, 3200];

function Dpi() {
  const { s, act } = useApp();
  const t = s.settings;
  const m = s.model;
  const [picked, setPicked] = useState(t.active_stage);
  const stage = Math.min(picked, t.dpi_stages.length - 1);
  const value = t.dpi_stages[stage];
  const [typed, setTyped] = useState(String(value));
  useEffect(() => setTyped(String(value)), [value]);
  const setDpi = (dpi: number) => {
    const v = Math.min(m.dpiMax, Math.max(m.dpiMin, Math.round(dpi / m.dpiStep) * m.dpiStep));
    if (v !== value) act({ type: "dpiStage", stage, dpi: v });
    else setTyped(String(v));
  };
  return (
    <Section title="DPI" aside={<span className="text-xs text-muted">Nút DPI trên chuột xoay vòng các mức</span>}>
      <div role="radiogroup" aria-label="Mức DPI" className="grid grid-cols-5 gap-2">
        {t.dpi_stages.map((dpi, i) => (
          <button
            key={i}
            role="radio"
            aria-checked={i === stage}
            onClick={() => setPicked(i)}
            className={cn(
              "flex flex-col items-start gap-1 rounded-[14px] border px-2.5 py-2 text-left transition-colors",
              i === stage ? "border-accent bg-accent-soft" : "border-line bg-card-2 hover:border-line-2",
            )}
          >
            <span className="flex items-center gap-1.5 text-[11px] text-muted">
              <span aria-hidden className="h-2 w-2 rounded-full" style={{ background: STAGE_COLORS[i % STAGE_COLORS.length] }} />
              Mức {i + 1}
            </span>
            <span className="font-display text-[17px] font-semibold tabular-nums">{dpi}</span>
            <span className={cn("whitespace-nowrap text-[10.5px] font-semibold", i === t.active_stage ? "text-accent-text" : "invisible")}>Đang dùng</span>
          </button>
        ))}
      </div>
      <div className="flex items-center gap-3">
        <Slider
          label={`DPI mức ${stage + 1}`}
          min={m.dpiMin}
          max={m.dpiMax}
          step={m.dpiStep}
          value={[value]}
          onValueChange={([v]) => setDpi(v)}
        />
        <input
          aria-label={`DPI mức ${stage + 1}`}
          type="number"
          inputMode="numeric"
          value={typed}
          onChange={(e) => setTyped(e.target.value)}
          onBlur={() => setDpi(Number(typed) || value)}
          onKeyDown={(e) => e.key === "Enter" && (e.target as HTMLInputElement).blur()}
          className="h-10 w-[84px] rounded-xl border border-line-2 bg-card-2 px-3 text-center text-[13px] font-semibold tabular-nums outline-none focus:border-accent"
        />
      </div>
      <div className="flex flex-wrap items-center gap-2">
        {PRESETS.map((p) => (
          <button
            key={p}
            onClick={() => setDpi(p)}
            className={cn(
              "h-8 rounded-full border px-3.5 text-[13px] transition-colors",
              p === value ? "border-accent bg-accent font-semibold text-on-accent" : "border-line-2 bg-card-2 text-sub hover:text-text",
            )}
          >
            {p}
          </button>
        ))}
        <span className="flex-1" />
        {stage !== t.active_stage && (
          <Button variant="ghost" size="sm" onClick={() => act({ type: "activeStage", stage })}>Dùng mức này</Button>
        )}
      </div>
      <div className="border-t border-line">
        <Row title="Giữ DPI khi dùng Bluetooth" sub="Thử nghiệm: cần giao thức Bluetooth của chuột" last>
          <Switch aria-label="Giữ DPI khi dùng Bluetooth" checked={t.dpi_over_bluetooth} onCheckedChange={(on) => act({ type: "dpiOverBluetooth", on })} />
        </Row>
      </div>
    </Section>
  );
}

// ---- Performance ----------------------------------------------------------------------------

const FLAGS: [SensorFlag, string, string][] = [
  ["motion_sync", "Motion Sync", "Chuyển động đều hơn, trễ thêm chút xíu"],
  ["angle_snapping", "Angle Snapping", "Làm thẳng nét kéo chuột, nên tắt khi chơi game"],
  ["ripple_control", "Ripple Control", "Giảm rung ở DPI rất cao"],
];

function Performance() {
  const { s, act } = useApp();
  const t = s.settings;
  return (
    <Section title="Hiệu năng" aside={<span className="text-xs text-muted">Để mặc định nếu không chắc</span>}>
      <div>
        <Row title="Tần số phản hồi" sub="Hz. Cao hơn thì mượt hơn nhưng tốn pin hơn" stacked>
          <Segmented
            wide
            label="Tần số phản hồi"
            value={String(t.polling_hz)}
            options={s.model.pollingRates.map((hz) => ({ value: String(hz), label: String(hz) }))}
            onChange={(v) => act({ type: "pollingRate", hz: Number(v) })}
          />
        </Row>
        <Row title="Khoảng cách nhấc (LOD)" sub="Chuột ngừng nhận khi nhấc cao hơn mức này">
          <Segmented<Lod>
            label="Khoảng cách nhấc"
            value={t.lod}
            options={[{ value: "mm07", label: "0.7 mm" }, { value: "mm1", label: "1 mm" }, { value: "mm2", label: "2 mm" }]}
            onChange={(lod) => act({ type: "lod", lod })}
          />
        </Row>
        <Row title="Debounce" sub="Tăng lên nếu chuột hay bị double-click">
          <div className="flex w-[180px] items-center gap-3">
            <Slider label="Debounce" min={0} max={s.model.maxDebounceMs} step={1} value={[t.debounce_ms]} onValueChange={([ms]) => act({ type: "debounce", ms })} />
            <span className="w-11 text-right text-[13px] font-semibold tabular-nums">{t.debounce_ms} ms</span>
          </div>
        </Row>
        {FLAGS.map(([flag, title, sub], i) => (
          <Row key={flag} title={title} sub={sub} last={i === FLAGS.length - 1}>
            <Switch aria-label={title} checked={t[flag]} onCheckedChange={(on) => act({ type: "sensorFlag", flag, on })} />
          </Row>
        ))}
      </div>
    </Section>
  );
}

// ---- More -----------------------------------------------------------------------------------

const SLEEP = [[30, "30 giây"], [60, "1 phút"], [120, "2 phút"], [300, "5 phút"], [600, "10 phút"]] as const;

function More() {
  const { s, act, backend, theme, setTheme } = useApp();
  const [note, setNote] = useState<string | null>(null);
  const run = (p: Promise<string | null>) => p.then((n) => n && setNote(n), (e) => setNote(`Không được: ${e}`));
  return (
    <>
      <Section title="Khác" aside={<span className="text-xs text-muted">Thay đổi được lưu vào chuột</span>}>
        <div>
          <Row title="Tự ngủ sau" sub="Khi dùng không dây">
            <Select
              label="Tự ngủ sau"
              className="w-[150px]"
              value={String(s.settings.sleep_secs)}
              options={SLEEP.map(([v, l]) => ({ value: String(v), label: l }))}
              onChange={(v) => act({ type: "sleep", secs: Number(v) })}
            />
          </Row>
          <Row title="Profile" sub="Lưu cài đặt ra file JSON hoặc nạp lại" last>
            <div className="flex gap-2">
              <Button size="sm" onClick={() => run(backend.saveProfile().then((p) => p && `Đã lưu ${p}`))}>Xuất</Button>
              <Button size="sm" onClick={() => run(backend.openProfile().then((ok) => (ok ? "Đã nạp profile" : null)))}>Nhập</Button>
            </div>
          </Row>
        </div>
        {note && <p role="status" className="-mt-1 text-xs text-muted">{note}</p>}
        <Button variant="ghost" size="sm" className="-ml-3.5 self-start text-bad hover:bg-bad/10" onClick={() => act({ type: "restoreDefaults" })}>
          Khôi phục mặc định
        </Button>
      </Section>
      <Section title="Ứng dụng">
        <div>
          <Row title="Giao diện" last>
            <Segmented<Theme>
              label="Giao diện"
              value={theme}
              options={[{ value: "system", label: "Tự động" }, { value: "light", label: "Sáng" }, { value: "dark", label: "Tối" }]}
              onChange={setTheme}
            />
          </Row>
        </div>
        <button onClick={() => backend.openSource()} className="self-start text-xs text-accent-text hover:underline">
          Mã nguồn trên GitHub
        </button>
      </Section>
    </>
  );
}

export function Page() {
  const [lit, setLit] = useState<ButtonId | null>(null);
  const pick = (b: ButtonId) => {
    setLit(b);
    const row = document.getElementById(`button-${b}`);
    row?.scrollIntoView({ behavior: "smooth", block: "center" });
    row?.querySelector<HTMLButtonElement>("button")?.focus({ preventScroll: true });
  };
  return (
    <div className="mx-auto flex max-w-[560px] flex-col gap-3.5">
      <Hero lit={lit} onPick={pick} />
      <Buttons lit={lit} setLit={setLit} />
      <Dpi />
      <Performance />
      <More />
    </div>
  );
}
