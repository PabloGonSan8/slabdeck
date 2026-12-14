//! Discord voice keys: mute, deafen and leave the channel, with their live state on the tablet.
//!
//! Talks to the Discord desktop app over its local RPC pipe (`\\.\pipe\discord-ipc-N`). Discord only
//! lets apps their own developer registered control voice (free, 2 minutes, see README "Discord"):
//! `discord.json` = `{ "client_id": "…", "client_secret": "…" }` in the deck folder. The token Discord
//! grants is cached in `discord-token.json`. Both files are personal and gitignored.
//!
//! Discord undoes RPC voice changes when the connection closes, so the deck keeps one open.
//!
//! The call screen on the tablet (`web/discord.html`):
//! - `GET  /discord`     `{ready, error, mute, deaf, in_channel, channel, members: [{id, name, avatar, vol, mute, self_mute, self_deaf, speaking, me}]}`
//! - `POST /discord`     `{"act": "mute"|"deafen"|"leave"}` or `{"user": id, "vol"?: 0-200, "mute"?: bool}` (only on this PC's Discord)
//! - `GET  /discord/ui`  the page itself, opened by the deck's "Back to Discord" pill
//! - `GET  /discord/avatar/<user id>/<hash>.png`  profile pictures through the PC (the tablet has no internet), cached in `discord-cache/`

use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{self, Cursor, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::Duration;
use tiny_http::{Header, Method, Request, Response};

/// Values of the `{"discord": …}` step.
pub const ACTIONS: [&str; 3] = ["mute", "deafen", "leave"];
const CONFIG: &str = "discord.json";
const TOKEN: &str = "discord-token.json";
const SCOPES: [&str; 3] = ["rpc", "rpc.voice.read", "rpc.voice.write"];
const POLL: Duration = Duration::from_millis(700);
const RETRY: Duration = Duration::from_secs(5);
const RED: &str = "#FF6B5E";
const OFF: &str = "#4A5360";
const PAGE: &str = include_str!("../web/discord.html");
const MAX_BODY: u64 = 4 * 1024;
const AVATARS: &str = "discord-cache";

#[derive(Clone)]
#[allow(clippy::struct_excessive_bools)] // mirrors Discord's own voice flags
struct Voice {
    ready: bool,
    mute: bool,
    deaf: bool,
    in_channel: bool,
    error: Option<String>,
    /// Voice channel name and the people in it, as `GET /discord` sends them (without `speaking`).
    channel: String,
    members: Vec<Value>,
    /// User ids talking right now (Discord's `SPEAKING_START` / `SPEAKING_STOP` events).
    speaking: Vec<String>,
}
const NOT_READY: Voice = Voice {
    ready: false, mute: false, deaf: false, in_channel: false, error: None,
    channel: String::new(), members: Vec::new(), speaking: Vec::new(),
};

static VOICE: Mutex<Voice> = Mutex::new(NOT_READY);
enum Act {
    Key(&'static str),
    User { id: String, vol: Option<u64>, mute: Option<bool> },
}
/// Action plus a "done" signal, so the press answers only once the new state is readable.
type Cmd = (Act, Sender<()>);
static CMDS: OnceLock<Sender<Cmd>> = OnceLock::new();
const ACT_WAIT: Duration = Duration::from_secs(2);

fn voice() -> MutexGuard<'static, Voice> {
    VOICE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Starts the background connection (once). Reconnects every few seconds while Discord is closed.
pub fn start() {
    let (tx, rx) = channel();
    if CMDS.set(tx).is_ok() {
        thread::spawn(move || loop {
            let error = session(&rx).err();
            *voice() = Voice { error, ..NOT_READY };
            while rx.try_recv().is_ok() {} // presses made while offline are stale by the time we're back
            thread::sleep(RETRY);
        });
    }
}

/// In a voice channel right now: the tablet offers a way back to the Discord folder.
pub fn in_call() -> bool {
    let v = voice();
    v.ready && v.in_channel
}

/// Runs a `{"discord": action}` step. Errors are shown on the tablet.
pub fn act(action: &str) -> Result<(), String> {
    let a = ACTIONS.iter().find(|x| **x == action).ok_or_else(|| crate::tr_with("discord.unknown_discord_action", &[&action]))?;
    send(Act::Key(a))
}

fn send(a: Act) -> Result<(), String> {
    {
        let v = voice();
        if !v.ready {
            return Err(v.error.clone().unwrap_or_else(|| crate::tr("discord.not_connected")));
        }
    }
    let (done, wait) = channel();
    CMDS.get().ok_or_else(|| crate::tr("discord.not_connected"))?.send((a, done)).map_err(|e| e.to_string())?;
    let _ = wait.recv_timeout(ACT_WAIT); // ponytail: slow/dropped = the regular poll catches up
    Ok(())
}

/// `/discord` and `/discord/ui`: the call screen.
pub fn handle(req: &mut Request, path: &str) -> Response<Cursor<Vec<u8>>> {
    let typed = |body: String, ct: &str| {
        let r = Response::from_string(body);
        match Header::from_bytes("Content-Type", ct) {
            Ok(h) => r.with_header(h),
            Err(()) => r,
        }
    };
    match (req.method(), path) {
        (Method::Get, "/discord/ui") => typed(PAGE.into(), "text/html; charset=utf-8"),
        (Method::Get, "/discord") => typed(call_json().to_string(), "application/json"),
        (Method::Post, "/discord") => {
            let mut raw = String::new();
            let _ = req.as_reader().take(MAX_BODY).read_to_string(&mut raw);
            let v: Value = serde_json::from_str(&raw).unwrap_or_default();
            let r = if let Some(a) = v["act"].as_str() {
                act(a)
            } else if let Some(id) = v["user"].as_str() {
                send(Act::User { id: id.into(), vol: v["vol"].as_u64().map(|x| x.min(200)), mute: v["mute"].as_bool() })
            } else {
                Err(crate::tr("common.invalid_json"))
            };
            match r {
                Ok(()) => typed(call_json().to_string(), "application/json"),
                Err(e) => Response::from_string(e).with_status_code(500),
            }
        }
        _ => Response::from_string("not found").with_status_code(404),
    }
}

fn call_json() -> Value {
    let v = voice().clone();
    let members: Vec<Value> = v
        .members
        .into_iter()
        .map(|mut m| {
            m["speaking"] = json!(m["id"].as_str().is_some_and(|id| v.speaking.iter().any(|s| s == id)));
            m
        })
        .collect();
    json!({ "ready": v.ready, "error": v.error, "mute": v.mute || v.deaf, "deaf": v.deaf,
            "in_channel": v.in_channel, "channel": v.channel, "members": members })
}

/// One person of `GET_SELECTED_VOICE_CHANNEL`'s `voice_states`, as the tablet draws it.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // clamped to 0-200 first
fn member(s: &Value, me: &str) -> Value {
    let u = &s["user"];
    let id = u["id"].as_str().unwrap_or_default();
    let name = [&s["nick"], &u["global_name"], &u["username"]].into_iter().find_map(|n| n.as_str().filter(|n| !n.is_empty()));
    let avatar = u["avatar"].as_str().map(|h| format!("/discord/avatar/{id}/{h}.png"));
    let vs = &s["voice_state"];
    json!({ "id": id, "name": name.unwrap_or("?"), "avatar": avatar, "vol": s["volume"].as_f64().map_or(100, |x| x.clamp(0.0, 200.0).round() as u64),
            "mute": s["mute"] == true, "self_mute": vs["self_mute"] == true || vs["mute"] == true,
            "self_deaf": vs["self_deaf"] == true || vs["deaf"] == true, "me": id == me })
}

/// Answers `/discord/avatar/<id>/<hash>.png`. Own thread: the first download takes a moment.
/// ponytail: the cache only grows, one ~4 KB file per person ever seen in a call; delete the folder to reset.
pub fn serve_avatar(req: Request, path: &str) {
    let res = match avatar(path.trim_start_matches("/discord/avatar/")) {
        Ok(b) => {
            let r = Response::from_data(b);
            let r = match Header::from_bytes("Content-Type", "image/png") {
                Ok(h) => r.with_header(h),
                Err(()) => r,
            };
            match Header::from_bytes("Cache-Control", "max-age=31536000, immutable") {
                Ok(h) => r.with_header(h), // a new picture gets a new hash
                Err(()) => r,
            }
        }
        Err(e) => Response::from_string(e).with_status_code(404),
    };
    if let Err(e) = req.respond(res) {
        eprintln!("respond failed: {e}");
    }
}

fn avatar(p: &str) -> Result<Vec<u8>, String> {
    // only "<digits>/<hash>.png": nothing else reaches the disk or the URL
    let (id, hash) = p.strip_suffix(".png").and_then(|p| p.split_once('/')).ok_or("bad avatar path")?;
    let ok = !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) && !hash.is_empty() && hash.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !ok {
        return Err("bad avatar path".into());
    }
    let file = Path::new(AVATARS).join(format!("{id}-{hash}.png"));
    if let Ok(b) = fs::read(&file) {
        return Ok(b);
    }
    let b = super::lol::curl(&format!("https://cdn.discordapp.com/avatars/{id}/{hash}.png?size=64"), false)?;
    let _ = fs::create_dir_all(AVATARS).and_then(|()| fs::write(&file, &b)); // ponytail: no cache = download again next time
    Ok(b)
}

/// Live look of Discord keys in `/state`: crossed-out mic or headphones in red while muted or deafened,
/// a red phone while in a voice channel (grey when there is nothing to hang up), all grey while offline.
/// `flip` is the look after a press, so the tablet can show it on tap without waiting for Discord.
pub fn decorate(b: &Value, out: &mut Value) {
    let Some(a) = super::items(&b["do"]).find_map(|s| s["discord"].as_str()) else { return };
    let v = voice().clone();
    if !v.ready {
        out["color"] = json!(OFF);
        return;
    }
    let on = match a {
        "mute" => v.mute || v.deaf, // deafened implies muted in Discord
        "deafen" => v.deaf,
        _ => v.in_channel,
    };
    let mut next = json!({ "icon": out["icon"], "color": out["color"], "active": false });
    paint(a, on, out);
    if a != "leave" || on {
        // nothing to hang up = pressing changes nothing
        paint(a, !on, &mut next);
        out["flip"] = next;
    }
}

fn paint(a: &str, on: bool, out: &mut Value) {
    match (a, on) {
        ("mute", true) => out["icon"] = json!("mic_off"),
        ("deafen", true) => out["icon"] = json!("headphones_off"),
        ("leave", false) => out["color"] = json!(OFF),
        _ => {}
    }
    if on {
        out["color"] = json!(RED);
        out["active"] = json!(true);
    }
}

fn session(rx: &Receiver<Cmd>) -> Result<(), String> {
    let cfg: Value = fs::read_to_string(CONFIG)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .ok_or_else(|| crate::tr("discord.discordjson_missing_see"))?;
    let mut rpc = Rpc::connect(cfg["client_id"].as_str().ok_or_else(|| crate::tr("discord.discordjson_clientid_missing"))?)?;
    rpc.login(&cfg)?;
    loop {
        rpc.refresh().map_err(|e| e.to_string())?;
        match rx.recv_timeout(POLL) {
            Ok((a, done)) => {
                rpc.act(&a).map_err(|e| e.to_string())?;
                rpc.refresh().map_err(|e| e.to_string())?;
                let _ = done.send(()); // the press may have stopped waiting
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

struct Rpc {
    pipe: File,
    nonce: u64,
    /// Our own user id, to tell "me" apart in the call.
    me: String,
    /// Voice channel whose speaking events we are subscribed to.
    listening: String,
}

impl Rpc {
    fn connect(client_id: &str) -> Result<Self, String> {
        for n in 0..10 {
            let Ok(pipe) = File::options().read(true).write(true).open(format!(r"\\.\pipe\discord-ipc-{n}")) else { continue };
            let mut rpc = Rpc { pipe, nonce: 0, me: String::new(), listening: String::new() };
            rpc.send(0, &json!({ "v": 1, "client_id": client_id })).map_err(|e| e.to_string())?;
            let (_, ready) = rpc.recv().map_err(|e| e.to_string())?;
            if ready["evt"] == "READY" {
                return Ok(rpc);
            }
            return Err(format!("Discord: {}", ready["message"].as_str().unwrap_or(&crate::tr("discord.connection_refused"))));
        }
        Err(crate::tr("discord.not_open"))
    }

    fn send(&mut self, op: u32, v: &Value) -> io::Result<()> {
        let body = v.to_string();
        let len = u32::try_from(body.len()).map_err(io::Error::other)?;
        let mut frame = Vec::with_capacity(8 + body.len());
        frame.extend(op.to_le_bytes());
        frame.extend(len.to_le_bytes());
        frame.extend(body.as_bytes());
        self.pipe.write_all(&frame)
    }

    fn recv(&mut self) -> io::Result<(u32, Value)> {
        let mut head = [0u8; 8];
        self.pipe.read_exact(&mut head)?;
        let op = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
        let len = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
        if len > 1 << 20 {
            return Err(io::Error::other(crate::tr("discord.frame_too")));
        }
        let mut body = vec![0u8; len as usize];
        self.pipe.read_exact(&mut body)?;
        Ok((op, serde_json::from_slice(&body).unwrap_or(Value::Null)))
    }

    /// One command. Outer error = the pipe broke (reconnect); inner error = Discord said no.
    fn call(&mut self, cmd: &str, args: &Value) -> io::Result<Result<Value, String>> {
        self.request(json!({ "cmd": cmd, "args": args }))
    }

    fn request(&mut self, mut frame: Value) -> io::Result<Result<Value, String>> {
        self.nonce += 1;
        let nonce = self.nonce.to_string();
        frame["nonce"] = json!(nonce);
        self.send(1, &frame)?;
        loop {
            let (op, v) = self.recv()?;
            match op {
                2 => return Err(io::Error::other(crate::tr_with("discord.closed_connection", &[&v["message"]]))),
                3 => self.send(4, &v)?, // ping -> pong
                _ if v["cmd"] == "DISPATCH" => speaking(&v),
                _ if v["nonce"] == nonce.as_str() => {
                    return Ok(if v["evt"] == "ERROR" {
                        Err(v["data"]["message"].as_str().map_or_else(|| crate::tr("discord.error"), str::to_owned))
                    } else {
                        Ok(v["data"].clone())
                    });
                }
                _ => {}
            }
        }
    }

    fn authenticate(&mut self, token: &str) -> Result<bool, String> {
        let r = self.call("AUTHENTICATE", &json!({ "access_token": token })).map_err(|e| e.to_string())?;
        if let Ok(d) = &r {
            d["user"]["id"].as_str().unwrap_or_default().clone_into(&mut self.me);
        }
        Ok(r.is_ok())
    }

    /// Cached token, then refresh token, then (first time or revoked) Discord's "Authorize" popup.
    fn login(&mut self, cfg: &Value) -> Result<(), String> {
        let saved: Value = fs::read_to_string(TOKEN).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        if let Some(t) = saved["access_token"].as_str() {
            if self.authenticate(t)? {
                return Ok(());
            }
        }
        if let Some(r) = saved["refresh_token"].as_str() {
            if let Ok(t) = token(cfg, &[("grant_type", "refresh_token"), ("refresh_token", r)]) {
                if self.authenticate(&t)? {
                    return Ok(());
                }
            }
        }
        let id = cfg["client_id"].as_str().unwrap_or_default();
        let granted = self
            .call("AUTHORIZE", &json!({ "client_id": id, "scopes": SCOPES }))
            .map_err(|e| e.to_string())?
            .map_err(|e| crate::tr_with("discord.not_authorized", &[&e]))?;
        let code = granted["code"].as_str().ok_or_else(|| crate::tr("discord.returned_no"))?;
        let t = token(cfg, &[("grant_type", "authorization_code"), ("code", code)])?;
        if self.authenticate(&t)? {
            Ok(())
        } else {
            Err(crate::tr("discord.rejected_token"))
        }
    }

    fn refresh(&mut self) -> io::Result<()> {
        let settings = self.call("GET_VOICE_SETTINGS", &json!({}))?;
        let channel = self.call("GET_SELECTED_VOICE_CHANNEL", &json!({}))?;
        let id = channel.as_ref().ok().and_then(|c| c["id"].as_str()).unwrap_or_default().to_owned();
        if id != self.listening {
            // ponytail: no UNSUBSCRIBE; stray events from the old channel only mark ids not in `members`
            voice().speaking.clear();
            if !id.is_empty() {
                for evt in ["SPEAKING_START", "SPEAKING_STOP"] {
                    let r = self.request(json!({ "cmd": "SUBSCRIBE", "evt": evt, "args": { "channel_id": id } }))?;
                    if let Err(e) = r {
                        eprintln!("Discord {evt}: {e}");
                    }
                }
            }
            self.listening = id;
        }
        let mut v = voice();
        match settings {
            Ok(s) => {
                v.ready = true;
                v.error = None;
                v.mute = s["mute"] == true;
                v.deaf = s["deaf"] == true;
            }
            Err(e) => {
                v.ready = false;
                v.error = Some(format!("Discord: {e}"));
            }
        }
        if let Ok(c) = channel {
            v.in_channel = !c.is_null();
            c["name"].as_str().unwrap_or_default().clone_into(&mut v.channel);
            v.members = super::items(&c["voice_states"]).map(|s| member(s, &self.me)).collect();
        }
        Ok(())
    }

    fn act(&mut self, a: &Act) -> io::Result<()> {
        let v = voice().clone();
        let r = match a {
            Act::User { id, vol, mute } => {
                let mut args = json!({ "user_id": id });
                if let Some(x) = vol {
                    args["volume"] = json!(x);
                }
                if let Some(m) = mute {
                    args["mute"] = json!(m);
                }
                self.call("SET_USER_VOICE_SETTINGS", &args)?
            }
            Act::Key("mute") => self.call("SET_VOICE_SETTINGS", &json!({ "mute": !(v.mute || v.deaf) }))?,
            Act::Key("deafen") => self.call("SET_VOICE_SETTINGS", &json!({ "deaf": !v.deaf }))?,
            Act::Key(_) => self.call("SELECT_VOICE_CHANNEL", &json!({ "channel_id": null }))?,
        };
        if let Err(e) = r {
            eprintln!("Discord: {e}");
        }
        Ok(())
    }
}

/// `SPEAKING_START` / `SPEAKING_STOP` for the channel we are in.
fn speaking(ev: &Value) {
    let Some(id) = ev["data"]["user_id"].as_str() else { return };
    let mut v = voice();
    v.speaking.retain(|s| s != id);
    if ev["evt"] == "SPEAKING_START" {
        v.speaking.push(id.to_owned());
    }
}

/// Exchanges a grant for a token at Discord's OAuth endpoint and caches it.
/// `curl.exe` ships with Windows 10+, so no HTTP crate; the body goes through stdin to keep
/// the client secret out of the process list.
fn token(cfg: &Value, grant: &[(&str, &str)]) -> Result<String, String> {
    let id = cfg["client_id"].as_str().unwrap_or_default();
    let secret = cfg["client_secret"].as_str().ok_or("discord.json: falta client_secret")?;
    let redirect = cfg["redirect_uri"].as_str().unwrap_or("http://localhost");
    let body = [("client_id", id), ("client_secret", secret), ("redirect_uri", redirect)]
        .iter()
        .chain(grant)
        .map(|(k, v)| format!("{k}={}", form_encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    let mut child = super::hidden(Command::new("curl.exe").args([
        "-s", "-m", "15", "-X", "POST", "https://discord.com/api/oauth2/token",
        "-H", "Content-Type: application/x-www-form-urlencoded", "--data-binary", "@-",
    ]))
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .spawn()
    .map_err(|e| format!("curl: {e}"))?;
    child.stdin.take().ok_or_else(|| crate::tr("discord.curl_has_no"))?.write_all(body.as_bytes()).map_err(|e| format!("curl: {e}"))?;
    let out = child.wait_with_output().map_err(|e| format!("curl: {e}"))?;
    let v: Value = serde_json::from_slice(&out.stdout).map_err(|_| crate::tr("discord.token_no_answer"))?;
    let Some(access) = v["access_token"].as_str() else {
        let why = v["error_description"].as_str().or_else(|| v["error"].as_str()).unwrap_or("?");
        return Err(crate::tr_with("discord.gave_no", &[&why]));
    };
    let _ = fs::write(TOKEN, v.to_string()); // a lost cache only means asking again next time
    Ok(access.to_owned())
}

fn form_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => char::from(b).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_encode_should_escape_reserved_bytes() {
        assert_eq!(form_encode("http://localhost"), "http%3A%2F%2Flocalhost");
        assert_eq!(form_encode("aZ09-_.~"), "aZ09-_.~");
        assert_eq!(form_encode("ñ"), "%C3%B1");
    }

    #[test]
    fn member_should_pick_nick_avatar_and_flags() {
        let s = json!({ "nick": "", "volume": 150.4, "mute": true,
            "user": { "id": "7", "username": "pab", "global_name": "Pablo", "avatar": "abc" },
            "voice_state": { "self_mute": false, "self_deaf": true } });
        let m = member(&s, "7");
        assert_eq!(m["name"], "Pablo"); // empty nick falls back
        assert_eq!(m["avatar"], "/discord/avatar/7/abc.png");
        assert_eq!((m["vol"].clone(), m["mute"].clone(), m["self_deaf"].clone(), m["me"].clone()), (json!(150), json!(true), json!(true), json!(true)));
        assert!(avatar("7/../x.png").is_err() && avatar("x/abc.png").is_err() && avatar("7/abc").is_err());
        let bare = member(&json!({ "user": { "id": "8", "username": "x" } }), "7");
        assert_eq!((bare["name"].clone(), bare["avatar"].clone(), bare["vol"].clone()), (json!("x"), Value::Null, json!(100)));
    }

    #[test]
    fn decorate_should_show_live_voice_state() {
        let key = |a: &str| json!({ "label": "x", "icon": "mic", "color": "#8C9EFF", "do": [{ "discord": a }] });
        let look = |a: &str| {
            let mut out = key(a);
            decorate(&key(a), &mut out);
            out
        };
        *voice() = Voice { ready: true, mute: true, in_channel: true, ..NOT_READY };
        assert_eq!(look("mute")["icon"], "mic_off");
        assert_eq!(look("mute")["color"], RED);
        assert_eq!(look("mute")["flip"], json!({ "icon": "mic", "color": "#8C9EFF", "active": false }));
        assert_eq!(look("deafen")["icon"], "mic"); // not deafened: unchanged
        assert_eq!(look("deafen")["flip"], json!({ "icon": "headphones_off", "color": RED, "active": true }));
        assert_eq!(look("leave")["flip"]["color"], OFF);
        assert_eq!(look("leave")["color"], RED);
        assert_eq!(look("leave")["active"], true);
        let was = voice().clone();
        *voice() = Voice { in_channel: false, ..was };
        assert_eq!(look("leave")["color"], OFF);
        assert!(look("leave").get("flip").is_none());
        *voice() = NOT_READY;
        assert_eq!(look("mute")["color"], OFF);
        assert_eq!(look("mute")["icon"], "mic");
        let mut other = json!({ "color": "#fff", "do": [{ "key": "f13" }] });
        decorate(&other.clone(), &mut other);
        assert_eq!(other["color"], "#fff");
    }
}
