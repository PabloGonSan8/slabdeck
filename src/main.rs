//! PC-side server for the tablet deck.
//!
//! - `GET  /`              tablet UI (`web/index.html`, embedded at build time)
//! - `GET  /state`         pages, notes, focus timer, PC load and Bluetooth batteries as JSON
//! - `GET  /events`        the same JSON, pushed whenever it changes (Server-Sent Events; what the tablet uses)
//! - `POST /notify`        body = text or `{"text": ...}`; shows on the tablet
//! - `POST /press/<p>/<b>` runs the steps of button `b` on page `p` (from `deck.json`)
//!
//! Buttons with `"view"` instead of `"do"` (e.g. the clock) are handled by the tablet alone.
//!
//! The tablet follows the PC: Windows lock, sleep or shutdown turns its screen off, unlock turns it on
//! (`adb shell input keyevent`). The `lock_sync` toggle key switches that off.
//!
//! Binds `127.0.0.1` only: the tablet reaches it through `adb reverse`.
//! Run it from the repo folder: `deck.json` / `deck.example.json` are read from the current dir.

mod discord;
mod editor;
mod ghub;
mod i18n;
mod lol;
mod mixer;
mod radios;
use i18n::{tr, tr_with};
use serde_json::{json, Value};
use std::error::Error;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{fs, thread};
use tiny_http::{Header, Method, Request, Response, Server};

const ADDR: &str = "127.0.0.1:8765";
const PAGE: &str = include_str!("../web/index.html");
/// Shared look of the companion screens (mixer, radios, G HUB, League, Discord).
const THEME: &str = include_str!("../web/theme.css");
/// Clock digits: Martian Mono (SIL OFL 1.1, `web/fonts/OFL.txt`), cut down to digits and a few symbols.
const CLOCK_FONT: &[u8] = include_bytes!("../web/fonts/martian-mono.woff2");
const MAX_BODY: u64 = 64 * 1024;
const MAX_NOTE_CHARS: usize = 200;
const KEEP_NOTES: usize = 20;
/// Switches the tablet can flip with `{"toggle": name}`. All start on.
const TOGGLES: [&str; 2] = ["ai_alerts", "lock_sync"];
/// The ones switched off, kept across restarts (personal, gitignored).
const OFF_FILE: &str = "toggles-off.json";

struct Note {
    id: u64,
    text: String,
    /// Small and self-dismissing on the tablet, instead of the full-screen alert.
    toast: bool,
}

#[derive(Default)]
struct State {
    /// Last few notes, in-memory and lost on restart, which is fine for pings.
    notes: Vec<Note>,
    next_note: u64,
    /// Unix seconds when the focus session ends; 0 = no session.
    focus_until: u64,
    focus_len: u64,
    /// Bumped on every toggle so a stale end-of-focus timer does nothing.
    focus_gen: u64,
    /// Names from `TOGGLES` switched off from the tablet.
    off: Vec<String>,
    /// Windows session is locked (from session notifications).
    pc_locked: bool,
    /// CPU and RAM load in percent, sampled every 2 s. `None` where unsupported.
    load: Option<(u8, u8)>,
    /// Connected Bluetooth devices that report a battery: `{name, level, kind}`.
    batteries: Vec<Value>,
}

#[derive(Clone, Default)]
struct Shared(Arc<Mutex<State>>);

impl Shared {
    /// Fresh state with the switches turned off in an earlier run still off.
    fn restored() -> Self {
        let st = Self::default();
        st.lock().off = fs::read_to_string(OFF_FILE).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        st
    }

    /// A panic in one handler thread must not take the whole deck down, so poisoning is ignored:
    /// `State` has no invariants that a half-finished update could break.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn push(&self, text: &str, toast: bool) {
        let text: String = text.trim().chars().take(MAX_NOTE_CHARS).collect();
        let mut s = self.lock();
        s.next_note += 1;
        let id = s.next_note;
        s.notes.push(Note { id, text: if text.is_empty() { tr("pc.done") } else { text }, toast });
        let extra = s.notes.len().saturating_sub(KEEP_NOTES);
        s.notes.drain(..extra);
    }

    /// Full-screen alert with a beep.
    fn notify(&self, text: &str) {
        self.push(text, false);
    }

    /// Small message that goes away by itself.
    fn toast(&self, text: &str) {
        self.push(text, true);
    }

    fn is_on(&self, toggle: &str) -> bool {
        !self.lock().off.iter().any(|t| t == toggle)
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn deck() -> Result<Value, String> {
    // deck.json is personal (gitignored); fall back to the example
    let f = if Path::new("deck.json").exists() { "deck.json" } else { "deck.example.json" };
    let txt = fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?;
    serde_json::from_str(&txt).map_err(|e| format!("{f}: {e}"))
}

/// Iterates a JSON array, or nothing if `v` is not an array.
fn items(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

// --- keyboard ---------------------------------------------------------------

/// Parses `"ctrl+shift+m"` into Windows virtual-key codes, in press order.
fn parse_combo(combo: &str) -> Result<Vec<u8>, String> {
    combo.to_lowercase().replace(' ', "").split('+').map(parse_key).collect()
}

fn parse_key(k: &str) -> Result<u8, String> {
    let vk = match k {
        "ctrl" => 0x11, "shift" => 0x10, "alt" => 0x12, "win" => 0x5B,
        "enter" => 0x0D, "esc" => 0x1B, "tab" => 0x09, "space" => 0x20,
        "backspace" => 0x08, "delete" => 0x2E, "insert" => 0x2D, "home" => 0x24, "end" => 0x23,
        "pageup" => 0x21, "pagedown" => 0x22, "left" => 0x25, "up" => 0x26,
        "right" => 0x27, "down" => 0x28, "printscreen" => 0x2C,
        "." | "period" => 0xBE, "," | "comma" => 0xBC, "-" | "minus" => 0xBD, "plus" => 0xBB,
        "play_pause" => 0xB3, "next" => 0xB0, "prev" => 0xB1, "stop" => 0xB2,
        "vol_up" => 0xAF, "vol_down" => 0xAE, "mute" => 0xAD,
        _ => match k.as_bytes() {
            [c] if c.is_ascii_alphanumeric() => c.to_ascii_uppercase(),
            [b'f', ..] => match k[1..].parse::<u8>() {
                Ok(n @ 1..=24) => 0x6F + n,
                _ => return Err(tr_with("pc.unknown_key", &[&k])),
            },
            _ => return Err(tr_with("pc.unknown_key", &[&k])),
        },
    };
    Ok(vk)
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn keybd_event(vk: u8, scan: u8, flags: u32, extra: usize);
}

/// Keys that need `KEYEVENTF_EXTENDEDKEY`: nav block, win, media. Not alt/ctrl: extended alt is
/// the right Alt, which is `AltGr` on Spanish layouts and turns alt+f4 into nothing.
fn is_extended(vk: u8) -> bool {
    matches!(vk, 0x21..=0x28 | 0x2C..=0x2E | 0x5B | 0xAD..=0xB3)
}

#[cfg(windows)]
fn press_keys(combo: &str) -> Result<(), String> {
    const KEYUP: u32 = 2;
    let vks = parse_combo(combo)?;
    let ext = |v: u8| u32::from(is_extended(v));
    // SAFETY: keybd_event only takes plain integers and has no memory-safety preconditions.
    unsafe {
        for &v in &vks {
            keybd_event(v, 0, ext(v), 0);
        }
        for &v in vks.iter().rev() {
            keybd_event(v, 0, ext(v) | KEYUP, 0);
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn press_keys(_: &str) -> Result<(), String> {
    Err(tr("pc.simulating_keys_only"))
}

// --- processes --------------------------------------------------------------

/// Child processes of a console app would each flash a console window; this keeps them hidden.
fn hidden(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

#[cfg(windows)]
fn shell(line: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    // raw_arg: hand the line to cmd untouched, so quotes and `&` in URLs work as typed
    hidden(Command::new("cmd").raw_arg(format!("/C {line}"))).spawn().map(drop).map_err(|e| e.to_string())
}

#[cfg(not(windows))]
fn shell(line: &str) -> Result<(), String> {
    Command::new("sh").arg("-c").arg(line).spawn().map(drop).map_err(|e| e.to_string())
}

fn adb_path() -> &'static str {
    static ADB: OnceLock<String> = OnceLock::new();
    ADB.get_or_init(|| {
        std::env::var("LOCALAPPDATA")
            .map(|d| format!(r"{d}\Android\Sdk\platform-tools\adb.exe"))
            .ok()
            .filter(|p| Path::new(p).exists())
            .unwrap_or_else(|| "adb".into()) // otherwise hope it's on PATH
    })
}

/// Runs adb, giving up after `wait` so a wedged adb never blocks the caller (shutdown allows ~5 s).
fn adb(args: &[&str], wait: Duration) -> Result<(), String> {
    let mut child = hidden(Command::new(adb_path()).args(args).stdout(Stdio::null()).stderr(Stdio::null()))
        .spawn()
        .map_err(|e| format!("adb: {e}"))?;
    let end = Instant::now() + wait;
    while Instant::now() < end {
        match child.try_wait() {
            Ok(Some(st)) if st.success() => return Ok(()),
            Ok(Some(st)) => return Err(tr_with("pc.adb_tablet_plugged", &[&args.join(" "), &st])),
            Ok(None) => thread::sleep(Duration::from_millis(40)),
            Err(e) => return Err(format!("adb: {e}")),
        }
    }
    let _ = child.kill();
    Err(tr("pc.adb_no_answer"))
}

// --- tablet screen follows the PC -------------------------------------------

fn tablet_screen(on: bool) {
    let key = if on { "KEYCODE_WAKEUP" } else { "KEYCODE_SLEEP" };
    // Best effort: with no tablet plugged in there is nothing to wake or put to sleep.
    let _ = adb(&["shell", "input", "keyevent", key], Duration::from_secs(3));
}

/// Turns the tablet screen on/off unless the `lock_sync` key is off.
fn sync_screen(st: &Shared, on: bool) {
    if st.is_on("lock_sync") {
        tablet_screen(on);
    }
}

fn set_pc_locked(st: &Shared, locked: bool) {
    st.lock().pc_locked = locked;
    sync_screen(st, !locked);
}

/// Re-creates the `adb reverse` tunnel every few seconds, so plugging the tablet in is all it takes.
/// Each time the tablet (re)appears while the PC is unlocked, its screen is woken.
/// ponytail: polling spawns one short adb process per tick; switch to `adb track-devices` if that ever matters.
fn keep_usb_tunnel(st: &Shared) {
    let port = ADDR.rsplit(':').next().unwrap_or("8765");
    let spec = format!("tcp:{port}");
    let mut connected = false;
    loop {
        // fails while no tablet is plugged in; that's the normal case
        let ok = adb(&["reverse", &spec, &spec], Duration::from_secs(10)).is_ok();
        if ok && !connected && !st.lock().pc_locked {
            sync_screen(st, true);
        }
        connected = ok;
        thread::sleep(Duration::from_secs(3));
    }
}

/// Hidden window that receives session (lock/unlock), power (sleep) and shutdown messages.
#[cfg(windows)]
mod session {
    use super::{set_pc_locked, sync_screen, Shared};
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    type WndProc = unsafe extern "system" fn(isize, u32, usize, isize) -> isize;

    #[repr(C)]
    #[allow(dead_code)] // read by Windows, not by us
    struct WndClassW {
        style: u32,
        wnd_proc: WndProc,
        cls_extra: i32,
        wnd_extra: i32,
        instance: isize,
        icon: isize,
        cursor: isize,
        background: isize,
        menu_name: *const u16,
        class_name: *const u16,
    }

    #[repr(C)]
    #[derive(Default)]
    #[allow(dead_code)] // filled and read by Windows
    struct Msg {
        hwnd: isize,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: [i32; 2],
        private: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassW(wc: *const WndClassW) -> u16;
        #[allow(clippy::too_many_arguments)]
        fn CreateWindowExW(
            ex_style: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32,
            parent: isize, menu: isize, instance: isize, param: *mut c_void,
        ) -> isize;
        fn GetMessageW(msg: *mut Msg, hwnd: isize, min: u32, max: u32) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
        fn DefWindowProcW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> isize;
    }
    #[link(name = "wtsapi32")]
    extern "system" {
        fn WTSRegisterSessionNotification(hwnd: isize, flags: u32) -> i32;
    }

    thread_local! {
        // The window procedure runs on the thread that pumps messages, so the state lives there.
        static STATE: RefCell<Option<Shared>> = const { RefCell::new(None) };
    }

    unsafe extern "system" fn proc(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize {
        const WM_QUERYENDSESSION: u32 = 0x0011;
        const WM_POWERBROADCAST: u32 = 0x0218;
        const WM_WTSSESSION_CHANGE: u32 = 0x02B1;
        const WTS_SESSION_LOCK: usize = 7;
        const WTS_SESSION_UNLOCK: usize = 8;
        const PBT_APMSUSPEND: usize = 4;
        const PBT_APMRESUMESUSPEND: usize = 7;
        if let Some(st) = STATE.with(|s| s.borrow().clone()) {
            match (msg, wparam) {
                (WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK) => set_pc_locked(&st, true),
                (WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK) => set_pc_locked(&st, false),
                // Shutdown and sleep: screen off without marking the session locked, so a resume
                // without a password prompt wakes the tablet again.
                (WM_QUERYENDSESSION, _) | (WM_POWERBROADCAST, PBT_APMSUSPEND) => sync_screen(&st, false),
                (WM_POWERBROADCAST, PBT_APMRESUMESUSPEND) if !st.lock().pc_locked => sync_screen(&st, true),
                _ => {}
            }
        }
        // SAFETY: forwarding the exact arguments Windows gave us. Also answers "yes" to shutdown queries.
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    /// Blocks forever pumping messages. Returns early only if Windows refuses the window.
    pub fn watch(st: Shared) {
        STATE.with(|s| *s.borrow_mut() = Some(st));
        let class: Vec<u16> = "DeckSessionWatch\0".encode_utf16().collect();
        // SAFETY: plain Win32 calls. `class` outlives the window because this function never returns
        // while the window exists, and `wc`/`msg` are valid for the calls that borrow them.
        unsafe {
            let instance = GetModuleHandleW(null());
            let wc = WndClassW {
                style: 0, wnd_proc: proc, cls_extra: 0, wnd_extra: 0, instance, icon: 0, cursor: 0,
                background: 0, menu_name: null(), class_name: class.as_ptr(),
            };
            if RegisterClassW(&raw const wc) == 0 {
                return eprintln!("{}", super::tr("pc.warn_no_session"));
            }
            // Top-level (not message-only) on purpose: only those receive shutdown and power broadcasts.
            let hwnd = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0, 0, 0, 0, 0, 0, 0, instance, null_mut());
            if hwnd == 0 || WTSRegisterSessionNotification(hwnd, 0) == 0 {
                return eprintln!("{}", super::tr("pc.warn_no_lock_events"));
            }
            let mut msg = Msg::default();
            while GetMessageW(&raw mut msg, 0, 0, 0) > 0 {
                DispatchMessageW(&raw const msg);
            }
        }
    }
}

// --- PC load ----------------------------------------------------------------

#[cfg(windows)]
mod load {
    #[repr(C)]
    #[allow(dead_code)] // filled by Windows
    struct MemStatus {
        len: u32,
        load: u32,
        rest: [u64; 7],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
        fn GlobalMemoryStatusEx(m: *mut MemStatus) -> i32;
    }

    /// `(idle, busy + idle)` CPU time since boot, in 100 ns units.
    pub fn cpu_times() -> Option<(u64, u64)> {
        let (mut idle, mut kernel, mut user) = (0, 0, 0);
        // SAFETY: three valid out-pointers; FILETIME is two u32s, which u64 matches in size and exceeds in alignment.
        let ok = unsafe { GetSystemTimes(&raw mut idle, &raw mut kernel, &raw mut user) } != 0;
        ok.then_some((idle, kernel + user)) // kernel time already includes idle
    }

    pub fn ram_percent() -> Option<u8> {
        let mut m = MemStatus { len: 0, load: 0, rest: [0; 7] };
        m.len = u32::try_from(std::mem::size_of::<MemStatus>()).ok()?;
        // SAFETY: `m` is a correctly sized MEMORYSTATUSEX with dwLength set, as the API requires.
        let ok = unsafe { GlobalMemoryStatusEx(&raw mut m) } != 0;
        ok.then(|| u8::try_from(m.load).unwrap_or(100))
    }
}

/// Busy share between two `cpu_times` samples, in percent.
fn cpu_percent((idle0, total0): (u64, u64), (idle1, total1): (u64, u64)) -> u8 {
    let total = total1.saturating_sub(total0);
    if total == 0 {
        return 0;
    }
    let busy = total.saturating_sub(idle1.saturating_sub(idle0));
    u8::try_from(busy * 100 / total).unwrap_or(100)
}

#[cfg(windows)]
fn sample_load(st: &Shared) {
    let Some(mut prev) = load::cpu_times() else { return };
    loop {
        thread::sleep(Duration::from_secs(2));
        let Some(cur) = load::cpu_times() else { continue };
        let ram = load::ram_percent().unwrap_or(0);
        st.lock().load = Some((cpu_percent(prev, cur), ram));
        prev = cur;
    }
}

// --- Bluetooth batteries ----------------------------------------------------

#[cfg(windows)]
mod battery;

/// GATT reads wake devices up, so once a minute is plenty (batteries drain slowly).
#[cfg(windows)]
fn sample_batteries(st: &Shared) {
    battery::init_thread();
    loop {
        let list = battery::read_all()
            .into_iter()
            .map(|b| json!({ "name": b.name, "level": b.level, "kind": b.kind }))
            .collect();
        st.lock().batteries = list;
        thread::sleep(Duration::from_secs(60));
    }
}

// --- steps ------------------------------------------------------------------

/// Starts a focus session of `minutes`, or cancels the running one.
fn toggle_focus(st: &Shared, minutes: u64) {
    let gen = {
        let mut s = st.lock();
        s.focus_gen += 1;
        if s.focus_until > now() {
            s.focus_until = 0;
            None
        } else {
            s.focus_until = now() + minutes * 60;
            s.focus_len = minutes * 60;
            Some(s.focus_gen)
        }
    };
    let Some(gen) = gen else {
        return st.toast(&tr("pc.focus_cancelled"));
    };
    st.toast(&tr_with("pc.focus_min", &[&minutes]));

    if let Ok(d) = deck() {
        for exe in items(&d["focus_close"]).filter_map(Value::as_str) {
            // Best effort: the app may simply not be running.
            let _ = hidden(Command::new("taskkill").args(["/IM", exe, "/F"])).output();
        }
    }
    let st = st.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(minutes * 60));
        let ended = {
            let mut s = st.lock();
            let current = s.focus_gen == gen;
            if current {
                s.focus_until = 0;
            }
            current
        };
        if ended {
            st.notify(&tr("pc.focus_session_over"));
        }
    });
}

fn run_step(st: &Shared, s: &Value) -> Result<(), String> {
    if let Some(k) = s["key"].as_str() {
        press_keys(k)
    } else if let Some(t) = s["open"].as_str() {
        shell(&format!("start \"\" \"{t}\"")) // program, file or URL, like Win+R
    } else if let Some(c) = s["cmd"].as_str() {
        shell(c)
    } else if let Some(a) = s["adb"].as_str() {
        adb(&a.split_whitespace().collect::<Vec<_>>(), Duration::from_secs(10))
    } else if let Some(ms) = s["wait"].as_u64() {
        thread::sleep(Duration::from_millis(ms));
        Ok(())
    } else if let Some(t) = s["notify"].as_str() {
        st.notify(t);
        Ok(())
    } else if let Some(t) = s["toast"].as_str() {
        st.toast(t);
        Ok(())
    } else if let Some(m) = s["focus"].as_u64() {
        toggle_focus(st, m);
        Ok(())
    } else if let Some(a) = s["discord"].as_str() {
        discord::act(a)
    } else if let Some(t) = s["toggle"].as_str().filter(|t| TOGGLES.contains(t)) {
        let mut state = st.lock();
        if let Some(i) = state.off.iter().position(|o| o == t) {
            state.off.remove(i);
        } else {
            state.off.push(t.into());
        }
        if !cfg!(test) {
            fs::write(OFF_FILE, json!(state.off).to_string()).map_err(|e| format!("{OFF_FILE}: {e}"))?;
        }
        Ok(())
    } else {
        Err(tr_with("pc.unknown_step", &[s]))
    }
}

/// Runs steps in order; the first error stops the button and is shown on the tablet.
fn run_steps(st: &Shared, steps: &[Value]) {
    if let Err(e) = steps.iter().try_for_each(|s| run_step(st, s)) {
        st.toast(&format!("Error: {e}"));
    }
}

// --- http -------------------------------------------------------------------

/// What the tablet needs to draw button `b`. A button with `"buttons"` is a folder: it opens a sub-menu
/// (any depth), and its LED is on while anything inside is on.
fn button_json(b: &Value, s: &State, focusing: bool) -> Value {
    let has_focus = items(&b["do"]).any(|x| x.get("focus").is_some());
    let toggle = items(&b["do"]).find_map(|x| x["toggle"].as_str());
    let on = toggle.is_some_and(|t| !s.off.iter().any(|o| o == t));
    let children: Option<Vec<Value>> =
        b["buttons"].as_array().map(|bs| bs.iter().map(|c| button_json(c, s, focusing)).collect());
    let inner_on = children.iter().flatten().any(|c| c["active"] == true);
    // A folder holding Discord controls keeps the tablet off the idle clock while open.
    let stay = items(&b["buttons"]).any(|c| items(&c["do"]).any(|x| x.get("discord").is_some()));
    let mut out = json!({ "label": b["label"], "icon": b["icon"], "color": b["color"], "view": b["view"],
            "hold": b["hold"].as_bool().unwrap_or(false), "toggle": toggle.is_some(),
            "cols": b["cols"], "buttons": children, "stay": stay,
            "active": (focusing && has_focus) || on || inner_on });
    discord::decorate(b, &mut out); // live mute/deafen/in-call look; only touches {"discord": …} keys
    out
}

fn state_json(st: &Shared) -> Result<Value, String> {
    let d = deck()?;
    let s = st.lock();
    let focusing = s.focus_until > now();
    let pages: Vec<Value> = items(&d["pages"])
        .map(|p| {
            let buttons: Vec<Value> = items(&p["buttons"]).map(|b| button_json(b, &s, focusing)).collect();
            json!({ "name": p["name"], "cols": p["cols"].as_u64().unwrap_or(4), "buttons": buttons })
        })
        .collect();
    let notes: Vec<Value> = s.notes.iter().map(|n| json!({ "id": n.id, "text": n.text, "toast": n.toast })).collect();
    let load = s.load.filter(|_| d["show_load"] != false).map(|(cpu, ram)| json!({ "cpu": cpu, "ram": ram }));
    Ok(json!({ "notes": notes, "pages": pages, "location": d["location"], "load": load,
               "batteries": s.batteries, "focus": s.focus_until.saturating_sub(now()), "focus_len": s.focus_len,
               "lol": lol::in_game(), "call": discord::in_call(), "lang": i18n::lang(), "hour12": d["hour12"] }))
}

fn body_text(req: &mut Request) -> String {
    let mut raw = Vec::new();
    // A short or failed read just yields a shorter note; nothing to recover.
    let _ = req.as_reader().take(MAX_BODY).read_to_end(&mut raw);
    // Windows PowerShell 5.1 sends cp1252; latin-1 decoding covers its accents
    String::from_utf8(raw).unwrap_or_else(|e| e.into_bytes().iter().map(|&b| char::from(b)).collect())
}

/// `/press/<page>/<button>[/<button inside that folder>...]` → that button's steps.
fn button_steps(deck: &Value, path: &str) -> Option<Vec<Value>> {
    let ix: Vec<usize> = path.strip_prefix("/press/")?.split('/').map(str::parse).collect::<Result<_, _>>().ok()?;
    let (page, buttons) = ix.split_first()?;
    if buttons.is_empty() {
        return None;
    }
    let b = buttons.iter().fold(&deck["pages"][page], |node, &i| &node["buttons"][i]);
    b["do"].as_array().cloned()
}

/// `GET /weather`: Open-Meteo forecast for `deck.json`'s `location`. The PC fetches it because the tablet is on USB and
/// often has no internet of its own. Only the coordinates are sent; free, no key.
fn weather(req: Request) {
    let res = deck().and_then(|d| {
        let (Some(lat), Some(lon)) = (d["location"]["lat"].as_f64(), d["location"]["lon"].as_f64()) else {
            return Err("deck.json has no location".to_string());
        };
        http_get(&forecast_url(lat, lon))
    });
    let r = match (res, header("Content-Type", "application/json")) {
        (Ok(body), Ok(h)) => Response::from_string(body).with_header(h),
        (Err(e), _) => Response::from_string(e).with_status_code(502),
        (_, Err(e)) => Response::from_string(e.to_string()).with_status_code(500),
    };
    let _ = req.respond(r);
}

/// Now, the next hours (the clock shows up to +12 h, so two days cover late evening) and today's/tomorrow's sun.
/// Times come back in the location's own time zone (`timezone=auto`, offset in `utc_offset_seconds`).
fn forecast_url(lat: f64, lon: f64) -> String {
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}\
         &current=temperature_2m,relative_humidity_2m,apparent_temperature,is_day,weather_code,wind_speed_10m,\
         wind_direction_10m,uv_index&hourly=temperature_2m,weather_code,precipitation_probability,is_day\
         &daily=temperature_2m_max,temperature_2m_min,sunrise,sunset&timezone=auto&forecast_days=2"
    )
}

/// Quiet 200 ms ticks before `/events` sends a keep-alive comment (~15 s), so a vanished tablet ends its thread.
const SSE_HEARTBEAT: u32 = 75;

/// What `/events` sends after reading the state `now`: the state when it changed, a keep-alive comment after
/// `SSE_HEARTBEAT` quiet ticks, otherwise nothing.
fn sse_next(now: String, last: &mut String, quiet: &mut u32) -> Option<String> {
    if now != *last {
        *quiet = 0;
        let msg = format!("data: {now}\n\n"); // serde_json never writes a raw newline, so one `data:` line is enough
        *last = now;
        Some(msg)
    } else if *quiet >= SSE_HEARTBEAT {
        *quiet = 0;
        Some(":\n\n".to_owned())
    } else {
        *quiet += 1;
        None
    }
}

/// `GET /events`: the `/state` JSON again whenever it changes (Server-Sent Events), on one connection that stays open.
/// The tablet's `WebView` spends ~25 ms of main thread on every new request, so polling `/state` every 1.5 s showed up
/// as a hitch every 1.5 s; a pushed message costs ~1 ms there.
/// ponytail: re-reads the state every 200 ms per open tablet; a change notification if more clients ever appear.
fn events(req: Request, st: &Shared) {
    use std::io::Write;
    let mut out = req.into_writer();
    let mut msg = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n\
                   retry: 1500\n\n"
        .to_owned();
    let (mut last, mut quiet) = (String::new(), 0);
    loop {
        // deck.json unreadable (mid-save): hang up; the tablet shows "no connection" and reconnects
        let Ok(now) = state_json(st) else { return };
        if let Some(m) = sse_next(now.to_string(), &mut last, &mut quiet) {
            msg.push_str(&m);
        }
        if !msg.is_empty() {
            if out.write_all(msg.as_bytes()).and_then(|()| out.flush()).is_err() {
                return; // tablet gone or page reloaded
            }
            msg.clear();
        }
        thread::sleep(Duration::from_millis(200));
    }
}

/// ponytail: `curl` ships with Windows 10+ (and Linux/macOS); `WinRT` `HttpClient` failed TLS here (`0x80072F8F`).
fn http_get(url: &str) -> Result<String, String> {
    let out = hidden(Command::new("curl").args(["-sSf", "-m", "4", url]).stdin(Stdio::null()))
        .output()
        .map_err(|e| format!("weather: curl: {e}"))?;
    if !out.status.success() {
        return Err(format!("weather: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("weather: {e}"))
}

fn header(name: &str, value: &str) -> Result<Header, Box<dyn Error>> {
    Header::from_bytes(name, value).map_err(|()| format!("bad header {name}").into())
}

/// `deck notify <name> [ignored...]`: tells a running deck that an AI tool finished.
/// Extra arguments are ignored on purpose: Codex appends a JSON payload to its `notify` command.
/// Never fails loudly: a hook must not break the AI tool when the deck isn't running.
fn send_ai_notice(name: &str) {
    use std::io::Write;
    use std::net::TcpStream;
    let body = tr_with("pc.finished", &[&name]);
    let req = format!(
        "POST /notify?from=ai HTTP/1.1\r\nHost: {ADDR}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let Ok(addr) = ADDR.parse() else { return };
    if let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_secs(2)) {
        let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
        let _ = s.write_all(req.as_bytes());
        let _ = s.read(&mut [0u8; 64]); // wait for the reply so the server has read the body
    }
}

#[allow(clippy::too_many_lines)] // the router: one arm per screen
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("notify") {
        send_ai_notice(&args.get(2).cloned().unwrap_or_else(|| tr("pc.the_ai")));
        return Ok(());
    }
    if args.get(1).map(String::as_str) == Some("edit") {
        editor::open_window();
        return Ok(());
    }

    // Double-clicked from Explorer the current dir is the exe's folder, not the repo with deck.json.
    // ponytail: build-time repo path; breaks if the repo moves (then launch from the repo folder).
    if !Path::new("deck.json").exists() && !Path::new("deck.example.json").exists() {
        let _ = std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"));
    }
    let Ok(server) = Server::http(ADDR) else {
        // Already running (autostart): a double-click means "show me the deck", so open the editor.
        editor::open_window();
        return Ok(());
    };
    let html = header("Content-Type", "text/html; charset=utf-8")?;
    let json_ct = header("Content-Type", "application/json")?;
    let js = header("Content-Type", "text/javascript; charset=utf-8")?;
    let css = header("Content-Type", "text/css; charset=utf-8")?;
    let woff2 = header("Content-Type", "font/woff2")?;
    let no_store = header("Cache-Control", "no-store")?;
    let st = Shared::restored();
    {
        let st = st.clone();
        thread::spawn(move || keep_usb_tunnel(&st));
    }
    #[cfg(windows)]
    {
        let (a, b, c) = (st.clone(), st.clone(), st.clone());
        thread::spawn(move || session::watch(a));
        thread::spawn(move || sample_load(&b));
        thread::spawn(move || sample_batteries(&c));
    }
    discord::start(); // own thread; reconnects every 5 s while Discord is closed
    lol::start(); // own thread; watches for a League match on 127.0.0.1:2999
    println!("SlabDeck server on http://{ADDR}");

    for mut req in server.incoming_requests() {
        let path = req.url().split('?').next().unwrap_or("/").to_owned();
        if path.starts_with("/discord/avatar/") && *req.method() == Method::Get {
            thread::spawn(move || discord::serve_avatar(req, &path));
            continue;
        }
        if path.starts_with("/lol/dd/") && *req.method() == Method::Get {
            thread::spawn(move || lol::serve_dd(req, &path)); // icon downloads must not stall /state
            continue;
        }
        let ok = || Response::from_string("{\"ok\":true}").with_header(json_ct.clone());
        // A web page in any browser could POST here (no CORS preflight for simple requests) and press keys or run
        // commands. Browsers always send Origin on POST; the tablet's is ours, and curl/hooks send none.
        let foreign = *req.method() != Method::Get
            && req.headers().iter().any(|h| h.field.equiv("Origin") && h.value.as_str() != format!("http://{ADDR}"));
        if path == "/weather" && *req.method() == Method::Get {
            thread::spawn(move || weather(req)); // internet fetch takes a while
            continue;
        }
        if path == "/events" && *req.method() == Method::Get {
            let st = st.clone();
            thread::spawn(move || events(req, &st)); // stays open for as long as the page does
            continue;
        }
        if !foreign && (path == "/radios/bt" || path == "/radios/wifi") && *req.method() == Method::Post {
            thread::spawn(move || radios::connect(req, &path)); // BT / Wi-Fi connect takes seconds
            continue;
        }
        let res = match (req.method(), path.as_str()) {
            _ if foreign =>Response::from_string("forbidden").with_status_code(403),
            (_, "/editor" | "/config" | "/hour12") => editor::handle(&mut req, &path),
            (_, "/mixer" | "/mixer/ui") => mixer::handle(&mut req, &path),
            (_, "/discord" | "/discord/ui") => discord::handle(&mut req, &path),
            (_, "/radios" | "/radios/ui" | "/radios/bt" | "/radios/wifi") => radios::handle(&mut req, &path),
            (_, "/ghub" | "/ghub/ui") => ghub::handle(&mut req, &path),
            (Method::Get, "/lol" | "/lol/ui") => lol::handle(&path),
            (Method::Get, "/") => Response::from_string(PAGE).with_header(html.clone()),
            (Method::Get, "/i18n.js") => Response::from_string(i18n::script()).with_header(js.clone()),
            (Method::Get, "/theme.css") => Response::from_string(THEME).with_header(css.clone()),
            (Method::Get, "/fonts/martian-mono.woff2") => Response::from_data(CLOCK_FONT).with_header(woff2.clone()),
            (Method::Get, "/state") => match state_json(&st) {
                Ok(v) => Response::from_string(v.to_string()).with_header(json_ct.clone()),
                Err(e) => Response::from_string(e).with_status_code(500),
            },
            (Method::Post, "/notify") => {
                let raw = body_text(&mut req);
                let from_ai = req.url().contains("from=ai");
                if !from_ai || st.is_on("ai_alerts") {
                    let parsed = serde_json::from_str::<Value>(&raw).ok();
                    st.notify(parsed.as_ref().and_then(|v| v["text"].as_str()).unwrap_or(&raw));
                }
                ok()
            }
            (Method::Post, p) => match deck().ok().and_then(|d| button_steps(&d, p)) {
                // Discord-only keys answer once Discord applied the change (≤2 s), so the tablet's
                // next /state already shows it. Anything else may wait for minutes: own thread.
                Some(steps) if steps.iter().all(|s| s.get("discord").is_some()) => {
                    run_steps(&st, &steps);
                    ok()
                }
                Some(steps) => {
                    let st = st.clone();
                    thread::spawn(move || run_steps(&st, &steps));
                    ok()
                }
                None => Response::from_string("no such button").with_status_code(404),
            },
            _ => Response::from_string("not found").with_status_code(404),
        };
        if let Err(e) = req.respond(res.with_header(no_store.clone())) {
            eprintln!("respond failed: {e}"); // client went away; keep serving
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    /// Fetches the real forecast (needs internet): `cargo test weather -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs internet"]
    fn weather_should_fetch_forecast() {
        let body = super::http_get(&super::forecast_url(40.4, -3.7));
        println!("{body:?}");
        assert!(body.is_ok_and(|b| b.contains("\"uv_index\"") && b.contains("\"precipitation_probability\"")));
    }

    use super::*;

    #[test]
    fn sse_next_should_send_changes_and_keep_alive_only_when_quiet() {
        let (mut last, mut quiet) = (String::new(), 0);
        assert_eq!(sse_next("{\"a\":1}".into(), &mut last, &mut quiet).as_deref(), Some("data: {\"a\":1}\n\n"));
        for _ in 0..SSE_HEARTBEAT {
            assert_eq!(sse_next("{\"a\":1}".into(), &mut last, &mut quiet), None);
        }
        assert_eq!(sse_next("{\"a\":1}".into(), &mut last, &mut quiet).as_deref(), Some(":\n\n"));
        assert_eq!(sse_next("{\"a\":2}".into(), &mut last, &mut quiet).as_deref(), Some("data: {\"a\":2}\n\n"));
    }

    #[test]
    fn parse_combo_should_keep_modifier_order() {
        assert_eq!(parse_combo("ctrl+shift+m"), Ok(vec![0x11, 0x10, 0x4D]));
    }

    #[test]
    fn parse_combo_should_ignore_case_and_spaces() {
        assert_eq!(parse_combo("Win + E"), Ok(vec![0x5B, 0x45]));
    }

    #[test]
    fn parse_combo_should_map_function_keys() {
        assert_eq!(parse_combo("f5"), Ok(vec![0x74]));
    }

    #[test]
    fn parse_combo_should_map_media_keys() {
        assert_eq!(parse_combo("play_pause"), Ok(vec![0xB3]));
    }

    #[test]
    fn parse_combo_should_map_punctuation() {
        assert_eq!(parse_combo("win+."), Ok(vec![0x5B, 0xBE]));
    }

    #[test]
    fn parse_combo_should_reject_unknown_key() {
        assert!(parse_combo("ctrl+banana").is_err());
    }

    #[test]
    fn parse_combo_should_reject_f25() {
        assert!(parse_combo("f25").is_err());
    }

    #[test]
    fn cpu_percent_should_count_non_idle_share() {
        assert_eq!(cpu_percent((100, 1000), (175, 1100)), 25);
    }

    #[test]
    fn cpu_percent_should_survive_no_elapsed_time() {
        assert_eq!(cpu_percent((5, 10), (5, 10)), 0);
    }

    #[test]
    fn notes_should_keep_only_the_latest_with_rising_ids() {
        let st = Shared::default();
        for i in 0..30 {
            st.toast(&i.to_string());
        }
        let s = st.lock();
        assert_eq!(s.notes.len(), KEEP_NOTES);
        assert_eq!(s.notes.last().map(|n| n.id), Some(30));
    }

    #[test]
    fn toggle_should_flip_and_unknown_toggle_should_fail() {
        let st = Shared::default();
        assert!(st.is_on("lock_sync"));
        assert_eq!(run_step(&st, &json!({ "toggle": "lock_sync" })), Ok(()));
        assert!(!st.is_on("lock_sync"));
        assert!(run_step(&st, &json!({ "toggle": "banana" })).is_err());
    }

    /// Every button on every page, folders included, at any depth.
    fn all_buttons(v: &Value) -> Vec<&Value> {
        items(&v["buttons"]).flat_map(|b| std::iter::once(b).chain(all_buttons(b))).collect()
    }

    #[test]
    fn modifiers_should_not_be_extended() {
        let ext = |k| is_extended(parse_key(k).unwrap());
        assert!(!ext("alt") && !ext("ctrl") && !ext("shift") && !ext("f4"));
        assert!(ext("win") && ext("left") && ext("delete") && ext("vol_up") && ext("play_pause"));
    }

    #[test]
    fn button_steps_should_follow_folders() {
        let d = json!({ "pages": [{ "buttons": [
            { "do": [{ "key": "a" }] },
            { "buttons": [{ "do": [{ "key": "b" }] }, { "buttons": [{ "do": [{ "key": "c" }] }] }] }
        ] }] });
        assert_eq!(button_steps(&d, "/press/0/0"), Some(vec![json!({ "key": "a" })]));
        assert_eq!(button_steps(&d, "/press/0/1/0"), Some(vec![json!({ "key": "b" })]));
        assert_eq!(button_steps(&d, "/press/0/1/1/0"), Some(vec![json!({ "key": "c" })]));
        assert_eq!(button_steps(&d, "/press/0/1"), None, "a folder has no steps of its own");
        assert_eq!(button_steps(&d, "/press/0"), None);
        assert_eq!(button_steps(&d, "/press/0/x"), None);
    }

    #[test]
    fn folder_should_light_up_when_something_inside_is_on() {
        let s = State::default();
        let folder = json!({ "buttons": [{ "do": [{ "toggle": "ai_alerts" }] }] });
        assert_eq!(button_json(&folder, &s, false)["active"], true);
    }

    #[test]
    fn example_deck_should_only_use_known_steps_keys_and_toggles() {
        let d: Value = serde_json::from_str(include_str!("../deck.example.json")).expect("example deck is valid JSON");
        let known = ["key", "open", "cmd", "adb", "wait", "notify", "toast", "focus", "toggle", "discord"];
        let bad: Vec<String> = items(&d["pages"])
            .flat_map(all_buttons)
            .flat_map(|b| items(&b["do"]).map(move |s| (b, s)))
            .filter(|(_, s)| {
                !known.iter().any(|k| s.get(k).is_some())
                    || s["key"].as_str().is_some_and(|k| parse_combo(k).is_err())
                    || s["toggle"].as_str().is_some_and(|t| !TOGGLES.contains(&t))
            })
            .map(|(b, s)| format!("{}: {s}", b["label"]))
            .collect();
        assert!(bad.is_empty(), "{bad:?}");
    }
}
