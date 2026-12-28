import { activity } from "./i18n/activity";
import { catalogs, readPreference, resolveLanguage, savePreference, type Preference } from "./i18n";
import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";

type Device = { name: string; address: string; rssi: number };
type Progress = { sent: number; total: number };
type StorageInfo = { used: number; total: number };
type PickerResult =
  | { status: "pending" | "missing" }
  | { status: "selected"; path: string }
  | { status: "cancelled" }
  | { status: "error"; message: string };

type Screen = "connect" | "install";
type InstallKind = "watchface" | "quickapp";
type Messages = (typeof catalogs)["en"];
type StatusKey = {
  [K in keyof Messages]: Messages[K] extends string ? K : never
}[keyof Messages];

type WatchState = "idle" | "busy" | "progress" | "ok" | "error";

function isQuickAppPath(path: string): boolean {
  return /\.rpk$/i.test(path);
}

function fmtMB(bytes: number): string {
  return (bytes / 1048576).toFixed(2) + " MB";
}

function fmtBytes(bytes: number): string {
  if (bytes >= 1048576) return (bytes / 1048576).toFixed(1) + " MB";
  if (bytes >= 1024) return (bytes / 1024).toFixed(0) + " KB";
  return bytes + " B";
}

/** 圆形表盘半径 / 周长 */
const FACE_R = 84;
const FACE_C = 2 * Math.PI * FACE_R;

/**
 * 签名元素：仿手环 OLED 屏的圆形表盘。
 * 状态、进度都通过它表达：环形进度 + 刻度 + 中心状态。
 */
function WatchFace({
  state,
  status,
  pct,
}: {
  state: WatchState;
  status: string;
  pct: number;
}) {
  const ticks = [];
  for (let i = 0; i < 24; i++) {
    const major = i % 6 === 0;
    const angle = (i / 24) * Math.PI * 2 - Math.PI / 2;
    const r1 = major ? 92 : 89;
    const r2 = 94;
    ticks.push(
      <line
        key={i}
        x1={100 + r1 * Math.cos(angle)}
        y1={100 + r1 * Math.sin(angle)}
        x2={100 + r2 * Math.cos(angle)}
        y2={100 + r2 * Math.sin(angle)}
        className={major ? "face-tick face-tick--major" : "face-tick"}
      />
    );
  }
  const clamped = Math.max(0, Math.min(100, pct));
  const ringOffset = FACE_C * (1 - clamped / 100);

  return (
    <div className={`watchface watchface--${state}`} role="status" aria-label={status}>
      <svg viewBox="0 0 200 200" className="watchface__svg">
        <circle className="face-ring face-ring--track" cx="100" cy="100" r={FACE_R} />
        <circle
          className="face-ring face-ring--value"
          cx="100"
          cy="100"
          r={FACE_R}
          strokeDasharray={FACE_C}
          strokeDashoffset={ringOffset}
        />
        {ticks}
      </svg>
      <div className="watchface__content">
        <div className="watchface__pct">
          {state === "progress" ? `${Math.round(clamped)}%` : "—"}
        </div>
        <div className="watchface__status">{status}</div>
      </div>
    </div>
  );
}

function App() {
  const [preference, setPreference] = useState(readPreference);
  const [systemLanguage, setSystemLanguage] = useState(navigator.language);
  const language = resolveLanguage(preference, systemLanguage);
  const t = catalogs[language];

  useEffect(() => {
    const update = () => setSystemLanguage(navigator.language);
    window.addEventListener("languagechange", update);
    return () => window.removeEventListener("languagechange", update);
  }, []);

  useEffect(() => {
    document.documentElement.lang = language;
    document.title = t.title;
    void invoke("set_language", { language }).catch((reason) => setError(String(reason)));
  }, [language, t]);
  const [screen, setScreen] = useState<Screen>("connect");
  const [devices, setDevices] = useState<Device[]>([]);
  const [selected, setSelected] = useState<Device | null>(null);
  const [manualMac, setManualMac] = useState("");
  const [authkey, setAuthkey] = useState("");
  const [rememberAuthkey, setRememberAuthkey] = useState(false);
  const [binPath, setBinPath] = useState("");
  const [installKind, setInstallKind] = useState<InstallKind>("watchface");
  const [storage, setStorage] = useState<StorageInfo | null>(null);
  const [progress, setProgress] = useState<Progress>({ sent: 0, total: 0 });
  const [logs, setLogs] = useState<string[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [picking, setPicking] = useState(false);
  const pickInFlight = useRef(false);
  const pickerRequestId = useRef(0);
  const activePickerRequest = useRef<number | null>(null);
  const [watchState, setWatchState] = useState<WatchState>("idle");
  const [watchStatus, setWatchStatus] = useState<StatusKey>("waiting");

  const logRef = useRef<HTMLDivElement>(null);
  const isAndroid = /Android/i.test(navigator.userAgent);

  const log = (entry: string) => {
    setLogs((previous) => [...previous, entry]);
  };

  const applyPickedFile = (picked: string) => {
    setBinPath(picked);
    setInstallKind(isQuickAppPath(picked) ? "quickapp" : "watchface");
    log(activity.selected(picked));
  };

  // 日志自动滚到底
  useEffect(() => {
    if (logRef.current) {
      logRef.current.scrollTop = logRef.current.scrollHeight;
    }
  }, [logs]);

  // 优先从系统安全存储加载 authkey；Android 无保存值时再尝试自动检测。
  useEffect(() => {
    let cancelled = false;
    const loadAuthkey = async () => {
      let loaded = false;
      try {
        const saved = await invoke<string | null>("get_saved_authkey");
        if (!cancelled && saved) {
          setAuthkey(saved);
          setRememberAuthkey(true);
          setSuccess(t.loaded);
          loaded = true;
        }
      } catch {
        /* 当前平台没有可用的已保存 authkey 时静默继续 */
      }
      if (cancelled || loaded || !isAndroid) return;
      try {
        const val = await invoke<string>("read_authkey");
        if (!cancelled && val.startsWith("FOUND|")) {
          setAuthkey(val.slice(6));
          setSuccess(t.detected);
        }
      } catch {
        /* 自动读取失败不打扰用户，可手动输入 */
      }
    };
    void loadAuthkey();
    return () => {
      cancelled = true;
    };
  }, [isAndroid]);

  // 记住上次连接：MAC 地址可普通持久化，authkey 只经过系统安全存储。
  useEffect(() => {
    try {
      const mac = localStorage.getItem("minstall.lastMac");
      localStorage.removeItem("minstall.lastAuthkey");
      if (mac) setManualMac(mac);
    } catch {
      /* 读取失败忽略 */
    }
  }, []);

  useEffect(() => {
    const un = listen<Progress>("install:progress", (e) => {
      setProgress(e.payload);
      setWatchState("progress");

      log(activity.progress(e.payload.sent, e.payload.total));
    });
    return () => {
      un.then((f) => f());
    };
  }, []);

  useEffect(() => {
    if (!isAndroid || !picking) return;
    const requestId = activePickerRequest.current;
    if (requestId === null) return;
    let stopped = false;
    let polling = false;
    let missingCount = 0;
    const startedAt = Date.now();

    const finish = (result: PickerResult) => {
      if (stopped || activePickerRequest.current !== requestId) return;
      if (result.status === "selected") applyPickedFile(result.path);
      if (result.status === "error") setError(result.message);
      activePickerRequest.current = null;
      pickInFlight.current = false;
      setPicking(false);
      void invoke("ack_file_picker_result", { requestId });
    };

    const poll = async () => {
      if (stopped || polling || document.hidden) return;
      if (Date.now() - startedAt > 120_000) {
        finish({ status: "error", message: t.pickerTimeout });
        return;
      }
      polling = true;
      try {
        const result = await Promise.race([
          invoke<PickerResult>("get_file_picker_result", { requestId }),
          new Promise<never>((_, reject) =>
            window.setTimeout(() => reject(new Error(t.pollTimeout)), 2_000)
          ),
        ]);
        if (result.status === "pending") missingCount = 0;
        if (result.status === "missing") {
          missingCount += 1;
          if (missingCount < 40) return;
          finish({ status: "error", message: t.missing });
          return;
        }
        if (result.status !== "pending") finish(result);
      } catch {
        // IPC 可能在系统选择器切换 Activity 时丢失，下一轮继续查询。
      } finally {
        polling = false;
      }
    };

    const timer = window.setInterval(() => void poll(), 250);
    const onVisibilityChange = () => {
      if (!document.hidden) void poll();
    };
    document.addEventListener("visibilitychange", onVisibilityChange);
    void poll();
    return () => {
      stopped = true;
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", onVisibilityChange);
    };
  }, [isAndroid, picking]);

  const doScan = async () => {
    setError(null);
    setWatchState("busy");
    setWatchStatus("scanning");
    setBusy(true);
    try {
      const found = await invoke<Device[]>("scan_devices");
      setDevices(found);
      setWatchState("idle");
      setWatchStatus("waiting");
      log(activity.scanned(found.length));
    } catch (e) {
      setError(String(e));
      setWatchState("error");
      setWatchStatus("scanFailed");
    } finally {
      setBusy(false);
    }
  };

  const doConnect = async () => {
    const address = selected?.address ?? manualMac.trim();
    if (!address) return;
    setError(null);
    setSuccess(null);
    setLogs([]);
    setBusy(true);
    setWatchState("busy");
    setWatchStatus("connecting");
    try {
      await invoke("connect", { address });
      log(activity.connectedTo(address));
      setWatchStatus("authenticating");
      await invoke("authenticate", { authkey });
      log(activity.authenticated);
      // MAC 可普通持久化；authkey 仅在用户同意时写入系统安全存储。
      try {
        localStorage.setItem("minstall.lastMac", address);
      } catch {
        /* MAC 保存失败不影响连接 */
      }
      try {
        if (rememberAuthkey) {
          await invoke("save_authkey", { authkey });
          log(activity.saved);
        } else {
          await invoke("clear_saved_authkey");
        }
      } catch (e) {
        setError(t.saveFailed(e));
      }
      setWatchState("ok");
      setWatchStatus("ready");
      // 认证后查询手环存储
      try {
        const st = await invoke<StorageInfo>("get_storage_info");
        setStorage(st);
        log(activity.storageLog(fmtMB(st.used), fmtMB(st.total)));
      } catch (e) {
        log(activity.storageFailed(e));
      }
      setScreen("install");
    } catch (e) {
      setError(String(e));
      setWatchState("error");
      setWatchStatus("connectionFailed");
    } finally {
      setBusy(false);
    }
  };

  const pickFile = async () => {
    if (pickInFlight.current) return;
    pickInFlight.current = true;
    setPicking(true);

    if (isAndroid) {
      const requestId = ++pickerRequestId.current;
      activePickerRequest.current = requestId;
      void invoke("start_file_picker", { requestId }).catch((reason) => {
        if (activePickerRequest.current !== requestId) return;
        setError(String(reason));
        activePickerRequest.current = null;
        pickInFlight.current = false;
        setPicking(false);
      });
      return;
    }

    try {
      const picked = await open({
        title: t.choose,
        multiple: false,
        filters: [
          { name: t.faces, extensions: ["bin", "face"] },
          { name: t.packages, extensions: ["rpk"] },
          { name: t.all, extensions: ["*"] },
        ],
      });
      if (typeof picked === "string") applyPickedFile(picked);
    } catch (reason) {
      setError(String(reason));
    } finally {
      pickInFlight.current = false;
      setPicking(false);
    }
  };

  const refreshStorage = async () => {
    try {
      const st = await invoke<StorageInfo>("get_storage_info");
      setStorage(st);
      log(activity.storageLog(fmtMB(st.used), fmtMB(st.total)));
    } catch (e) {
      log(activity.storageFailed(e));
    }
  };

  const doInstall = async () => {
    setError(null);
    setSuccess(null);
    setLogs([]);
    setProgress({ sent: 0, total: 0 });
    setBusy(true);
    setWatchState("busy");
    setWatchStatus("preparing");
    try {
      const outcome = installKind === "quickapp"
        ? await invoke<"confirmed" | "transferred">("install_quick_app", {
            rpkPath: binPath,
          })
        : await invoke<"confirmed" | "transferred">("install_watchface", {
            binPath,
          });
      const name = binPath.split(/[\\/]/).pop() ?? binPath;
      const kind = installKind === "quickapp" ? "quickApp" : "face";
      if (outcome === "confirmed") {
        log(activity.confirmed(catalogs.en[kind]));
        setSuccess(t.installedName(t[kind], name));
        setWatchState("ok");
        setWatchStatus("installed");
      } else {
        log(activity.transferredLog(catalogs.en[kind]));
        setSuccess(t.transferredName(t[kind], name));
        setWatchState("ok");
        setWatchStatus("transferred");
      }
      // 安装后刷新存储
      try {
        const st = await invoke<StorageInfo>("get_storage_info");
        setStorage(st);
        log(activity.storageLog(fmtMB(st.used), fmtMB(st.total)));
      } catch {
        // 存储刷新失败不影响结果
      }
    } catch (e) {
      setError(String(e));
      setWatchState("error");
      setWatchStatus("installFailed");
    } finally {
      setBusy(false);
    }
  };

  const doDisconnect = async () => {
    setError(null);
    setSuccess(null);
    setWatchState("busy");
    setWatchStatus("disconnecting");
    try {
      await invoke("disconnect");
      setSelected(null);
      setBinPath("");
      setInstallKind("watchface");
      setStorage(null);
      setProgress({ sent: 0, total: 0 });
      setScreen("connect");
      setWatchState("idle");
      setWatchStatus("waiting");
    } catch (e) {
      setError(String(e));
    }
  };

  const pct =
    progress.total > 0 ? Math.round((progress.sent / progress.total) * 100) : 0;

  return (
    <main className="app">
      <header className="masthead">
        <div className="masthead__brand">
          <span className="masthead__logo">◉</span>
          <div>
            <h1>minstall</h1>
            <p className="masthead__sub">{t.subtitle}</p>
          </div>
        </div>
        <div className={`conn-badge conn-badge--${screen === "install" ? "on" : "off"}`}>
          <span className="conn-badge__dot" />
          {screen === "install" ? t.connected : t.disconnected}
        </div>
        <label className="language">
          {t.language}
          <select
            value={preference}
            disabled={busy || picking}
            onChange={(event) => {
              const next = event.target.value as Preference;
              savePreference(next);
              setPreference(next);
              setSuccess(null);
              setError(null);
            }}
          >
            <option value="auto">{t.auto}</option>
            <option value="zh" lang="zh">中文</option>
            <option value="en" lang="en">English</option>
            <option value="de" lang="de">Deutsch</option>
          </select>
        </label>
      </header>

      <WatchFace state={watchState} status={watchState === "progress"
        ? t.sending(fmtBytes(progress.sent), fmtBytes(progress.total))
        : t[watchStatus]} pct={pct} />

      {error && <div className="alert alert--error">{error}</div>}
      {success && <div className="alert alert--success">{success}</div>}

      {screen === "connect" && (
        <section className="card">
          <div className="step-head">
            <span className="step-head__no">1</span>
            <div>
              <h2>{t.connectTitle}</h2>
              <p className="step-head__hint">
                {t.formats}
                <br />
                {t.instructions}
              </p>
            </div>
          </div>

          <div className="field">
            <label className="field__label">{t.device}</label>
            <button
              className="btn btn--ghost btn--block"
              onClick={doScan}
              disabled={busy}
            >
              {busy ? t.scanning : t.scan}
            </button>
            {devices.length === 0 && !busy ? (
              <p className="empty-hint">
                {t.noBand}
              </p>
            ) : (
              <ul className="device-list">
                {devices.map((d) => (
                  <li
                    key={d.address}
                    className={
                      selected?.address === d.address ? "device-list__item is-selected" : "device-list__item"
                    }
                  >
                    <label>
                      <input
                        type="radio"
                        name="dev"
                        checked={selected?.address === d.address}
                        onChange={() => setSelected(d)}
                      />
                      <span className="device-list__name">{d.name}</span>
                      <span className="device-list__addr">{d.address}</span>
                      <span className="device-list__rssi">{d.rssi} dBm</span>
                    </label>
                  </li>
                ))}
              </ul>
            )}
          </div>

          <div className="field">
            <label className="field__label" htmlFor="manual-mac">
              {t.manualMac}
            </label>
            <input
              id="manual-mac"
              className="input input--mono"
              placeholder="2C:0D:CF:73:D9:95"
              value={manualMac}
              onChange={(e) => setManualMac(e.target.value)}
              spellCheck={false}
            />
          </div>

          <div className="field">
            <label className="field__label" htmlFor="authkey">
              {t.key}
            </label>
            <div className="input-wrap">
              <input
                id="authkey"
                className="input input--mono"
                type="text"
                placeholder="xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
                value={authkey}
                onChange={(e) => setAuthkey(e.target.value)}
                spellCheck={false}
              />
              {isAndroid && (
                <button
                  className="btn btn--ghost"
                  onClick={async () => {
                    setError(null);
                    try {
                      const val = await invoke<string>("read_authkey");
                      if (val.startsWith("FOUND|")) {
                        setAuthkey(val.slice(6));
                        setSuccess(t.detected);
                        setError(null);
                      } else if (val === "DIR_MISSING") {
                        setError(
                          t.noFolder
                        );
                      } else if (val === "NEED_PERMISSION") {
                        setError(t.permission);
                        await invoke("open_storage_permission_settings");
                      } else {
                        setError(
                          t.noKey
                        );
                      }
                    } catch (e) {
                      setError(String(e));
                    }
                  }}
                  type="button"
                >
                  {t.detect}
                </button>
              )}
            </div>
            <p className="field__note">
              {isAndroid
                ? t.androidHint
                : t.linuxHint}
            </p>
            <label className="secure-option">
              <input
                type="checkbox"
                checked={rememberAuthkey}
                onChange={async (event) => {
                  const checked = event.target.checked;
                  setRememberAuthkey(checked);
                  if (!checked) {
                    try {
                      await invoke("clear_saved_authkey");
                      setSuccess(t.removed);
                    } catch (e) {
                      setError(t.removeFailed(e));
                    }
                  }
                }}
              />
              <span>
                {t.remember}
                <small>{t.secure}</small>
              </span>
            </label>
          </div>

          <button
            className="btn btn--primary btn--block"
            disabled={(!selected && !manualMac.trim()) || authkey.length === 0 || busy}
            onClick={doConnect}
          >
            {busy ? t.connecting : t.connect}
          </button>
        </section>
      )}

      {screen === "install" && (
        <section className="card">
          <div className="step-head">
            <span className="step-head__no">2</span>
            <div>
              <h2>{installKind === "quickapp" ? t.installApp : t.installFace}</h2>
              <p className="step-head__hint">
                {installKind === "quickapp"
                  ? t.appHint
                  : t.fileHint}
              </p>
            </div>
          </div>

          {storage && (
            <div className="storage">
              <div className="storage__top">
                <span>{t.storage}</span>
                <button className="btn btn--ghost btn--sm" onClick={refreshStorage} disabled={busy}>
                  {t.refresh}
                </button>
              </div>
              <div className="storage__bar">
                <div
                  className="storage__fill"
                  style={{
                    width: `${Math.min(100, (storage.used / storage.total) * 100)}%`,
                  }}
                />
              </div>
              <div className="storage__meta">
                <span>
                  {t.used(fmtMB(storage.used), fmtMB(storage.total))}
                </span>
                <span>{t.free(fmtMB(storage.total - storage.used))}</span>
              </div>
            </div>
          )}

          <div className="field">
            <label className="field__label" htmlFor="bin-path">
              {installKind === "quickapp" ? t.packages : t.faces}
            </label>
            <div className="input-wrap">
              <input
                id="bin-path"
                className="input input--mono"
                placeholder={
                  installKind === "quickapp"
                    ? t.appPath
                    : t.filePath
                }
                value={binPath}
                onChange={(e) => {
                  setBinPath(e.target.value);
                  setInstallKind(isQuickAppPath(e.target.value) ? "quickapp" : "watchface");
                }}
                spellCheck={false}
              />
              <button className="btn btn--ghost" onClick={pickFile} disabled={busy || picking}>
                {picking ? t.opening : t.choose}
              </button>
            </div>
          </div>

          <div className="row">
            <button
              className="btn btn--primary btn--grow"
              disabled={!binPath || busy}
              onClick={doInstall}
            >
              {busy ? t.installing : installKind === "quickapp" ? t.installApp : t.installFace}
            </button>
            <button className="btn btn--ghost" onClick={doDisconnect} disabled={busy}>
              {t.disconnect}
            </button>
          </div>

          <div className="log-term" ref={logRef}>
            {logs.length === 0 ? (
              <span className="log-term__placeholder">
                {t.logPlaceholder}
              </span>
            ) : (
              logs.map((entry, i) => (
                <div key={i} className="log-term__line">
                  {entry}
                </div>
              ))
            )}
          </div>
        </section>
      )}

      <footer className="foot">
        {t.footer}
      </footer>
    </main>
  );
}

export default App;
