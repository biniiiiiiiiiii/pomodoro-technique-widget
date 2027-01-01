import { createRoot } from "react-dom/client";
import { useState, useEffect } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import tomato from "./tomato.svg";
import "./style.css";
import Settings from "./Settings";

const win = isTauri() ? getCurrentWindow() : null;
type State = [number, boolean];
function Buddy() {
  const [[seconds, running], set] = useState<State>([1500, false]);
  const [menu, show] = useState(false);
  const [pin, setPin] = useState(true);
  const [error, fail] = useState(false);
  async function command(cmd: string) {
    if (!win) return;
    try {
      set(await invoke<State>("clock", { cmd }));
      fail(false);
    } catch {
      fail(true);
    }
  }
  useEffect(() => {
    if (!running) return;
    const id = setInterval(() => command("read"), 500);
    return () => clearInterval(id);
  }, [running]);
  useEffect(() => {
    void command("read");
  }, []);
  const digits = (n: number) => String(n).padStart(2, "0");
  return (
    <main
      onContextMenu={(e) => {
        e.preventDefault();
        show(!menu);
      }}
      onKeyDown={(e) => {
        if (e.key === "Escape") show(false);
      }}
    >
      <div
        className="grip"
        title="拖动番茄移动 · 右键打开菜单"
        onMouseDown={(e) => {
          if (e.button === 0) void win?.startDragging();
        }}
      >
        <img src={tomato} alt="小番茄" width="48" height="48" draggable={false} />
      </div>
      {menu ? (
        <div className="menu">
          <button
            onClick={async () => {
              await win?.setAlwaysOnTop(!pin);
              setPin(!pin);
              show(false);
            }}
          >
            {pin ? "取消置顶" : "置顶"}
          </button>
          <button
            onClick={() => {
              void command("reset");
              show(false);
            }}
          >
            重置
          </button>
          <button onClick={() => win?.close()}>退出</button>
        </div>
      ) : (
        <>
          <section>
            <small>
              {error
                ? "连接失败"
                : !win
                  ? "静态预览"
                  : running
                    ? "专注中"
                    : seconds === 0
                      ? "已完成"
                      : seconds === 1500
                        ? "准备专注"
                        : "已暂停"}
            </small>
            <strong>
              {digits(Math.floor(seconds / 60))}:{digits(seconds % 60)}
            </strong>
          </section>
          <button
            className="play"
            disabled={!win}
            aria-label={running ? "暂停" : "开始"}
            onClick={() => command("toggle")}
          >
            <svg width="18" height="18" viewBox="0 0 18 18">
              <path
                fill="currentColor"
                d={running ? "M4 3h4v12H4zm6 0h4v12h-4z" : "M5 2l11 7-11 7z"}
              />
            </svg>
          </button>
        </>
      )}
      <button className="more" aria-label="菜单" onClick={() => show(!menu)}>
        {menu ? "×" : "•••"}
      </button>
    </main>
  );
}
createRoot(document.getElementById("root")!).render(location.hash.startsWith("#settings-") ? <Settings/> : <Buddy />);
