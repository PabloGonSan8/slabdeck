//! Desktop editor for `deck.json`, Stream Deck style.
//!
//! - `slabdeck edit`        opens the editor in its own window (`wry` + `WebView2`; a browser `--app` window as fallback)
//! - `GET  /editor`     the editor page (`web/editor.html`)
//! - `GET  /config`     the deck as JSON (`deck.json`, or the example until the first save)
//! - `PUT  /config`     validates, backs the old file up to `deck.json.bak` and writes `deck.json`
//! - `POST /hour12`     the clock's 24H/12H switch (`?on=1` / `?on=0`), saved the same way
//!
//! The tablet re-reads the deck on every poll, so a save shows up there within a second.

use super::{deck, items, parse_combo, tr, tr_with, ADDR, TOGGLES};
use serde_json::Value;
use std::fs;
use std::io::{Cursor, Read};
use std::net::TcpStream;
use std::path::Path;
use std::time::Duration;
use tiny_http::{Header, Method, Request, Response};

const PAGE: &str = include_str!("../web/editor.html");
const MAX_CONFIG: u64 = 1024 * 1024;
const STEPS: [&str; 10] = ["key", "open", "cmd", "adb", "wait", "notify", "toast", "focus", "toggle", "discord"];

type Res = Response<Cursor<Vec<u8>>>;

fn with_type(r: Res, ct: &str) -> Res {
    match Header::from_bytes("Content-Type", ct) {
        Ok(h) => r.with_header(h),
        Err(()) => r,
    }
}

/// Routes `/editor`, `/config` and `/hour12`.
pub fn handle(req: &mut Request, path: &str) -> Res {
    match (req.method(), path) {
        (Method::Get, "/editor") => with_type(Response::from_string(PAGE), "text/html; charset=utf-8"),
        (Method::Get, "/config") => match deck() {
            Ok(d) => with_type(Response::from_string(d.to_string()), "application/json"),
            Err(e) => Response::from_string(e).with_status_code(500),
        },
        // the clock's 24H/12H switch writes deck.json too: same origin rule
        (Method::Put, "/config") | (Method::Post, "/hour12") if !same_origin(req) => {
            Response::from_string(tr("editor.origin_not_allowed")).with_status_code(403)
        }
        (Method::Put, "/config") => match save(req) {
            Ok(()) => with_type(Response::from_string("{\"ok\":true}"), "application/json"),
            Err(e) => Response::from_string(e).with_status_code(400),
        },
        // one boolean, never anything the tablet could run
        (Method::Post, "/hour12") => match set_hour12(req.url().ends_with("on=1")) {
            Ok(()) => with_type(Response::from_string("{\"ok\":true}"), "application/json"),
            Err(e) => Response::from_string(e).with_status_code(500),
        },
        _ => Response::from_string("not found").with_status_code(404),
    }
}

/// A saved deck can run commands, so only the editor itself may write it: no other website
/// (Origin) and no DNS-rebinding name pointing at us (Host). PUT also forces a CORS preflight,
/// which this server never approves.
fn same_origin(req: &Request) -> bool {
    let get = |name: &'static str| req.headers().iter().find(|h| h.field.equiv(name)).map(|h| h.value.as_str());
    get("Host") == Some(ADDR) && get("Origin").is_none_or(|o| o == format!("http://{ADDR}"))
}

fn save(req: &mut Request) -> Result<(), String> {
    let mut txt = String::new();
    req.as_reader().take(MAX_CONFIG + 1).read_to_string(&mut txt).map_err(|e| tr_with("editor.unreadable_body", &[&e]))?;
    if txt.len() as u64 > MAX_CONFIG {
        return Err(tr("editor.configuration_too_large"));
    }
    let d: Value = serde_json::from_str(&txt).map_err(|e| tr_with("editor.invalid_json", &[&e]))?;
    write(&d)
}

/// `POST /hour12?on=1|0` from the clock's 24H/12H switch: stored in `deck.json` so it survives restarts.
fn set_hour12(on: bool) -> Result<(), String> {
    let mut d = deck()?;
    d["hour12"] = Value::Bool(on);
    write(&d)
}

/// Validates `d`, backs the old file up to `deck.json.bak` and writes `deck.json`.
fn write(d: &Value) -> Result<(), String> {
    let errors = validate(d);
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    let pretty = serde_json::to_string_pretty(d).map_err(|e| e.to_string())?;
    if Path::new("deck.json").exists() {
        fs::copy("deck.json", "deck.json.bak").map_err(|e| tr_with("editor.backup", &[&e]))?;
    }
    // write-then-rename: a crash mid-save never leaves a half-written deck.json
    fs::write("deck.json.tmp", pretty).map_err(|e| format!("deck.json.tmp: {e}"))?;
    fs::rename("deck.json.tmp", "deck.json").map_err(|e| format!("deck.json: {e}"))
}

/// Everything wrong with a deck, as "Página › Botón: problema" lines. Empty = OK.
fn validate(d: &Value) -> Vec<String> {
    let mut errs = Vec::new();
    match d["pages"].as_array() {
        Some(p) if !p.is_empty() => {}
        _ => errs.push(tr("editor.least_one_page")),
    }
    for (i, p) in items(&d["pages"]).enumerate() {
        let name = p["name"].as_str().map_or_else(|| tr_with("editor.page_n", &[&(i + 1)]), str::to_owned);
        if p["name"].as_str().is_none_or(|n| n.trim().is_empty()) {
            errs.push(tr_with("editor.name_missing", &[&name]));
        }
        check_cols(&p["cols"], &name, &mut errs);
        check_buttons(&p["buttons"], &name, &mut errs);
    }
    errs
}

fn check_cols(cols: &Value, at: &str, errs: &mut Vec<String>) {
    if !cols.is_null() && !cols.as_u64().is_some_and(|c| (1..=8).contains(&c)) {
        errs.push(tr_with("editor.columns_must_18", &[&at]));
    }
}

fn check_buttons(list: &Value, at: &str, errs: &mut Vec<String>) {
    if !list.is_array() {
        errs.push(tr_with("editor.button_list_missing", &[&at]));
        return;
    }
    for (i, b) in items(list).enumerate() {
        let here = format!("{at} › {}", b["label"].as_str().map_or_else(|| tr_with("editor.button_n", &[&(i + 1)]), str::to_owned));
        if b["label"].as_str().is_none() {
            errs.push(tr_with("editor.name_missing", &[&here]));
        }
        if b.get("buttons").is_some() {
            check_cols(&b["cols"], &here, errs);
            check_buttons(&b["buttons"], &here, errs); // folder
        } else if b.get("view").is_none() {
            items(&b["do"]).filter_map(|s| step_error(s).map(|e| format!("{here}: {e}"))).for_each(|e| errs.push(e));
        }
    }
}

fn step_error(s: &Value) -> Option<String> {
    let Some(kind) = STEPS.iter().find(|k| s.get(**k).is_some()) else { return Some(tr_with("editor.unknown_action", &[s])) };
    let v = &s[*kind];
    match *kind {
        "key" => v.as_str().map_or(Some(tr("editor.empty_key")), |k| parse_combo(k).err()),
        "wait" | "focus" => v.as_u64().is_none().then(|| tr_with("editor.must_number", &[kind])),
        "toggle" => (!v.as_str().is_some_and(|t| TOGGLES.contains(&t))).then(|| tr_with("editor.unknown_switch", &[v])),
        "discord" => (!v.as_str().is_some_and(|a| super::discord::ACTIONS.contains(&a))).then(|| tr_with("editor.unknown_discord_action", &[v])),
        _ => v.as_str().is_none_or(|t| t.trim().is_empty()).then(|| tr_with("editor.empty_field", &[kind])),
    }
}

/// `slabdeck edit`: the editor in its own app window, talking to the deck already running.
pub fn open_window() {
    let Ok(addr) = ADDR.parse() else { return };
    if TcpStream::connect_timeout(&addr, Duration::from_secs(1)).is_err() {
        eprintln!("{}", tr("editor.deck_not_running"));
        return;
    }
    let url = format!("http://{ADDR}/editor");
    #[cfg(windows)]
    match native::run(&url) {
        Ok(never) => match never {},
        Err(e) => eprintln!("WebView2: {e}"), // missing runtime (old Windows 10): fall back to a browser
    }
    // ponytail: any Chromium's --app gives a chromeless window for free; Edge can be uninstalled, so try a few
    let app = chromium().and_then(|exe| {
        std::process::Command::new(exe).arg(format!("--app={url}")).arg("--window-size=1280,820").spawn().ok()
    });
    if app.is_none() && super::shell(&format!("start \"\" \"{url}\"")).is_err() {
        println!("{}", tr_with("editor.open_in_browser", &[&url]));
    }
}

/// The editor in slabdeck's own window: `tao` makes the window, `wry` puts `WebView2` (part of Windows 11) in it.
#[cfg(windows)]
mod native {
    use std::convert::Infallible;
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoop};
    use tao::window::WindowBuilder;
    use windows::Win32::System::Console::{FreeConsole, GetConsoleProcessList};
    use wry::{WebContext, WebViewBuilder};

    /// Shows the window until it is closed, then ends the process. Returns only if it could not open.
    pub fn run(url: &str) -> Result<Infallible, String> {
        let event_loop = EventLoop::new();
        let window = WindowBuilder::new()
            .with_title("SlabDeck Editor")
            .with_inner_size(LogicalSize::new(1280.0, 820.0))
            .with_min_inner_size(LogicalSize::new(900.0, 600.0))
            .build(&event_loop)
            .map_err(|e| e.to_string())?;
        // WebView2 keeps its cache next to the exe by default, which may be read-only: keep it in LOCALAPPDATA.
        let data = std::env::var_os("LOCALAPPDATA").map(|d| std::path::Path::new(&d).join("slabdeck").join("webview"));
        let mut ctx = WebContext::new(data);
        let webview = WebViewBuilder::new_with_web_context(&mut ctx).with_url(url).build(&window).map_err(|e| e.to_string())?;
        hide_own_console();
        event_loop.run(move |event, _, flow| {
            let _keep = (&webview, &ctx);
            *flow = ControlFlow::Wait;
            if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
                *flow = ControlFlow::Exit;
            }
        })
    }

    /// Closes the console window Windows opens for a double-click or shortcut; a terminal we were run from stays.
    fn hide_own_console() {
        let mut ids = [0u32; 2];
        // SAFETY: plain Win32 calls; the buffer outlives the call and its length is passed with it.
        unsafe {
            if GetConsoleProcessList(&mut ids) == 1 {
                let _ = FreeConsole();
            }
        }
    }
}

/// First installed Chromium-based browser (they all support `--app`).
fn chromium() -> Option<std::path::PathBuf> {
    const EXES: [&str; 3] =
        [r"Microsoft\Edge\Application\msedge.exe", r"Google\Chrome\Application\chrome.exe", r"BraveSoftware\Brave-Browser\Application\brave.exe"];
    let roots: Vec<_> = ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"].iter().filter_map(std::env::var_os).collect();
    EXES.iter().flat_map(|e| roots.iter().map(move |r| Path::new(r).join(e))).find(|p| p.exists())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn example_deck_should_validate() {
        let d: Value = serde_json::from_str(include_str!("../deck.example.json")).expect("valid JSON");
        assert_eq!(validate(&d), Vec::<String>::new());
    }

    #[test]
    fn validate_should_report_bad_steps_inside_folders() {
        let d = json!({ "pages": [{ "name": "P", "buttons": [
            { "label": "F", "buttons": [{ "label": "X", "do": [{ "key": "ctrl+nope" }, { "toggle": "banana" }, { "rm": "-rf" }] }] },
            { "label": "Reloj", "view": "clock" }
        ]}]});
        let e = validate(&d);
        assert_eq!(e.len(), 3, "{e:?}");
        assert!(e.iter().all(|x| x.starts_with("P › F › X:")), "{e:?}");
        assert_eq!(validate(&json!({ "pages": [] })).len(), 1);
    }
}
