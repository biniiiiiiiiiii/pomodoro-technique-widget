import { useEffect, useRef, useState, type CSSProperties } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import themes from "./themes.json";
import atlasUrl from "../native/src/buddy.idx?url";
import "./settings.css";

const params = location.hash.split("-").slice(1);
const linked = isTauri() && params.at(-1) === "live";
const defaultTimes = ["25", "5", "15", "4"];
const labels = ["专注时长", "短休息", "长休息", "长休间隔"];
const tabs = ["时间设置", "外观设置", "提醒设置"];
const modes = ["准备专注", "专注中", "已暂停", "短休息", "长休息", "已完成"];
type View = [number, number, number, number, number, number];
const initial: View = [0, 0, 100, 0, 1500, 0];
let atlas: Promise<Uint8Array> | undefined;
function Face({
  id,
  mode = 0,
  moving = false,
}: {
  id: number;
  mode?: number;
  moving?: boolean;
}) {
  const el = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const canvas = el.current!;
    let live = true;
    let timer = 0;
    atlas ??= fetch(atlasUrl)
      .then((r) => r.arrayBuffer())
      .then((b) => new Uint8Array(b));
    atlas
      .then((bytes) => {
        if (!live) return;
        const ctx = canvas.getContext("2d")!;
        const image = ctx.createImageData(56, 48);
        function draw(frame: number) {
          const start = 1024 + ((id * 6 + mode) * 6 + frame) * 2688;
          for (let i = 0; i < 2688; i++) {
            const k = bytes[start + i] * 4;
            image.data[i * 4] = bytes[k + 2];
            image.data[i * 4 + 1] = bytes[k + 1];
            image.data[i * 4 + 2] = bytes[k];
            image.data[i * 4 + 3] = k ? 255 : 0;
          }
          ctx.putImageData(image, 0, 0);
        }
        const frames =
          moving && !matchMedia("(prefers-reduced-motion: reduce)").matches
            ? [2, 3, 1, 0]
            : [0];
        function step() {
          draw(frames.shift()!);
          if (frames.length) timer = window.setTimeout(step, 100);
        }
        step();
      })
      .catch(() => {
        canvas.replaceChildren(themes[id].name);
      });
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [id, mode, moving]);
  return <canvas width="56" height="48" ref={el} aria-hidden="true" />;
}
function Icon({ i }: { i: number }) {
  return (
    <svg
      viewBox="0 0 24 24"
      width="18"
      height="18"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {i === 0 ? (
        <>
          <circle cx="12" cy="12" r="9" />
          <path d="M12 7v5l3 2" />
        </>
      ) : i === 1 ? (
        <>
          <path d="M12 3a9 9 0 1 0 0 18c3 0 1-3 2-4.5s4 0 6-2C23 10 19 3 12 3Z" />
          <path strokeWidth="3" d="M7 12h.1M10 8h.1M15 8h.1M17 12h.1" />
        </>
      ) : (
        <path d="M5 11a7 7 0 1 1 14 0v3l2 3H3l2-3zM10 20q2 2 4 0" />
      )}
    </svg>
  );
}
function Scene({ view, minutes }: { view: View; minutes: number }) {
  const [id, style, zoom, , left, mode] = view;
  const t =
    mode === 0 && minutes >= 1 && minutes <= 99
      ? Math.floor(minutes) * 60
      : left;
  const time = [Math.floor(t / 60), t % 60]
    .map((x) => String(x).padStart(2, "0"))
    .join(":");
  return (
    <div className="scene" aria-label="伙伴预览">
      <svg
        className="land"
        viewBox="0 0 256 68"
        preserveAspectRatio="none"
        shapeRendering="crispEdges"
        aria-hidden="true"
      >
        <path
          fill="white"
          opacity=".83"
          d="M15 20v-3h5v-4h6v-3h10v3h4v3h6v4zM192 28v-3h5v-5h7v-3h10v4h6v3h7v4z"
        />
        <path
          fill="var(--light)"
          opacity=".5"
          d="M0 42h12v-4h13v-4h14v4h10v4h10v4h15v3h98v-4h13v-4h12v-3h18v-4h19v4h14v3h12v30H0z"
        />
        <path
          fill="var(--accent)"
          opacity=".18"
          d="M0 45h14v3h23v3h24v2h24v3h86v-3h34v-5h20v-4h19v-3h12v27H0z"
        />
        {[13, 36, 62, 201, 226, 247].map((x, i) => (
          <g
            key={x}
            transform={"translate(" + x + " " + (i % 2 ? 56 : 49) + ")"}
          >
            <path d="M0 1h1v6H0zM-2 4h2v1h-2z" fill="var(--label)" />
            <path
              d="M-1 -2h3v5h-3zM-2 -1h5v3h-5z"
              fill={i % 2 ? "white" : "var(--accent)"}
            />
            <path fill="#ffd466" d="M0 0h1v1H0z" />
          </g>
        ))}
      </svg>
      <div
        className={
          "model model" + style + (mode === 3 || mode === 4 ? " rest" : "")
        }
      >
        <div className="bubble">
          <div>
            <span>{modes[mode]}</span>
            <b>{time}</b>
          </div>
          <i className={[1, 3, 4].includes(mode) ? "pause" : ""} />
        </div>
        {style !== 2 && <Face id={id} mode={mode} moving />}
      </div>
      <span className="scene-tag">
        {themes[id].name} · {zoom}%
      </span>
    </div>
  );
}

export default function Settings() {
  const [page, tab] = useState(0);
  const [values, setValues] = useState(
    params.length >= 4 ? params.slice(0, 4) : defaultTimes,
  );
  const [reminders, flags] = useState(
    [0, 1, 2, 3].map((i) => params[i + 4] !== "0"),
  );
  const [view, setView] = useState<View>(initial);
  const [id, style, zoom, side] = view;
  const [hover, setHover] = useState(-1);
  const [error, fail] = useState("");
  const [syncError, warn] = useState("");
  const [saving, busy] = useState(false);
  const [ready, setReady] = useState(!linked);
  const queue = useRef(Promise.resolve());
  const version = useRef(0);
  const pending = useRef(false);
  const failed = useRef(false);
  function sync(field = 0, value = 0) {
    if (field) {
      fail("");
    }
    if (field)
      setView(
        (old) => old.map((n, i) => (i === field - 1 ? value : n)) as View,
      );
    if (!linked || saving) return;
    const seq = ++version.current;
    pending.current = true;
    queue.current = queue.current.then(async () => {
      try {
        const result = await invoke<View>("preview", { field, value });
        if (seq === version.current) {
          setView((old) =>
            old.every((n, i) => n === result[i]) ? old : result,
          );
          setReady(true);
          warn("");
          failed.current = false;
        }
      } catch (e) {
        failed.current = true;
        warn(String(e));
      } finally {
        if (seq === version.current) pending.current = false;
      }
    });
  }
  function close() {
    if (!saving && isTauri()) void getCurrentWindow().close();
  }
  useEffect(() => {
    if (!linked || saving) return;
    sync();
    const poll = setInterval(() => {
      if (!pending.current && !saving) sync();
    }, 350);
    return () => clearInterval(poll);
  }, [saving]);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") close();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [saving]);
  const invalid = values.findIndex(
    (v, i) => !/^\d+$/.test(v) || +v < 1 || +v > (i === 3 ? 12 : 99),
  );
  function change(i: number, value: string) {
    setValues((old) => old.map((v, j) => (i === j ? value : v)));
    fail("");
  }
  function reset() {
    setValues(defaultTimes);
    flags([true, true, true, true]);
    fail("");
    initial.slice(0, 4).forEach((v, i) => sync(i + 1, v));
  }
  const theme = themes[id];
  const colors = Object.fromEntries(
    Object.entries(theme).map(([key, val]) => ["--" + key, val]),
  ) as CSSProperties;
  function segments(name: string, field: number, items: string[]) {
    return (
      <div className="option">
        <b>{name}</b>
        <div className="segments" role="group" aria-label={name}>
          {items.map((v, i) => (
            <button
              type="button"
              key={v}
              aria-pressed={view[field - 1] === i}
              onClick={() => sync(field, i)}
            >
              {v}
            </button>
          ))}
        </div>
      </div>
    );
  }
  return (
    <form
      className="prefs"
      style={colors}
      noValidate
      onSubmit={async (e) => {
        e.preventDefault();
        if (saving || !ready) return;
        if (invalid >= 0) {
          tab(0);
          requestAnimationFrame(() =>
            document.getElementById("v" + invalid)?.focus(),
          );
          return;
        }
        busy(true);
        try {
          await queue.current;
          if (failed.current) throw Error("外观未同步，请重试");
          if (isTauri())
            await invoke("save_intervals", {
              values: values.map(Number),
              reminders,
            });
        } catch (err) {
          fail(String(err));
          busy(false);
        }
      }}
    >
      <header>
        <Face id={id} />
        <h1>伙伴设置</h1>
        <button type="button" disabled={saving || !ready} onClick={reset}>
          恢复默认
        </button>
      </header>
      <nav aria-label="设置分类">
        {tabs.map((name, i) => (
          <button
            type="button"
            key={i}
            aria-pressed={page === i}
            onClick={() => tab(i)}
          >
            <Icon i={i} />
            {name}
          </button>
        ))}
      </nav>
      <fieldset disabled={saving || !ready}>
        <Scene view={view} minutes={+values[0]} />
        {page === 0 && (
          <div className="time-page">
            <h2>计时安排</h2>
            {labels.map((name, i) => {
              const max = i === 3 ? 12 : 99;
              const step = (delta: number) =>
                change(
                  i,
                  String(
                    Math.max(1, Math.min(max, Math.trunc(+values[i]) + delta)),
                  ),
                );
              return (
                <div className="entry" key={i}>
                  <label htmlFor={"v" + i}>
                    <b>{name}</b>
                    <span>
                      {
                        [
                          "一次只做一件事",
                          "完成一轮专注后稍作休息",
                          "长休时跳过当轮短休息",
                          "每完成 " + (+values[3] || "—") + " 轮专注，长休一次",
                        ][i]
                      }
                    </span>
                  </label>
                  <div className="step">
                    <button
                      type="button"
                      aria-label={"减少" + name}
                      disabled={+values[i] <= 1}
                      onClick={() => step(-1)}
                    >
                      −
                    </button>
                    <input
                      id={"v" + i}
                      type="number"
                      min="1"
                      max={max}
                      required
                      value={values[i]}
                      aria-invalid={i === invalid}
                      onChange={(e) => change(i, e.target.value)}
                      onFocus={(e) => e.target.select()}
                    />
                    <button
                      type="button"
                      aria-label={"增加" + name}
                      disabled={+values[i] >= max}
                      onClick={() => step(1)}
                    >
                      +
                    </button>
                  </div>
                  <span>{i === 3 ? "轮" : "分钟"}</span>
                </div>
              );
            })}
            <p>保存后从下一段计时开始生效，当前倒计时不变。</p>
          </div>
        )}
        {page === 1 && (
          <>
            <h2>
              伙伴角色{" "}
              <span>
                {style === 2 ? "极简模式隐藏角色" : "点击角色，在桌面实时预览"}
              </span>
            </h2>
            <div className="roles">
              {themes.map((item, i) => (
                <button
                  key={i}
                  type="button"
                  aria-pressed={i === id}
                  onMouseEnter={() => setHover(i)}
                  onMouseLeave={() => setHover(-1)}
                  onClick={() => sync(1, i)}
                >
                  <Face id={i} moving={hover === i} />
                  {item.name}
                </button>
              ))}
            </div>
            {segments("展示模式", 2, ["伙伴", "胶囊", "极简"])}
            <div className="option">
              <label htmlFor="zoom">组件大小</label>
              <input
                id="zoom"
                type="range"
                value={zoom}
                min="50"
                max="300"
                onChange={(e) => sync(3, +e.target.value)}
              />
              <button
                type="button"
                className="percent"
                title="恢复 100%"
                onClick={() => sync(3, 100)}
              >
                {zoom}%
              </button>
            </div>
            {segments("工具条位置", 4, ["下方", "上方"])}
          </>
        )}
        {page === 2 && (
          <div className="reminder-page">
            <h2>到点提醒</h2>
            {["专注结束", "休息结束"].map((phase, row) => (
              <div className="alert" key={phase}>
                <h3>
                  {phase}
                  <span>{row ? "短休息和长休息共用" : "每轮专注结束时"}</span>
                </h3>
                {["系统通知", "声音提醒"].map((type, col) => {
                  const i = row * 2 + col;
                  return (
                    <div key={i} className="choice">
                      <span>{type}</span>
                      <button
                        type="button"
                        role="switch"
                        aria-label={phase + type}
                        aria-checked={reminders[i]}
                        onClick={() =>
                          flags((old) => old.map((v, j) => (i === j ? !v : v)))
                        }
                      />
                    </div>
                  );
                })}
              </div>
            ))}
            <p>隐藏到托盘后仍会提醒。暂停、重置或手动切换时不提醒。</p>
          </div>
        )}
      </fieldset>
      <footer>
        <span role="status">
          {syncError ||
            error ||
            (invalid >= 0
              ? labels[invalid] +
                "请输入 1 至 " +
                (invalid === 3 ? 12 : 99) +
                " 的整数。"
              : !ready
                ? "正在连接桌面伙伴…"
                : "")}
        </span>
        <button type="button" disabled={saving} onClick={close}>
          取消
        </button>
        <button type="submit" disabled={saving || !ready}>
          {saving ? "保存中…" : "保存设置"}
        </button>
      </footer>
    </form>
  );
}
