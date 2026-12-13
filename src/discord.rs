//! Discord voice keys: mute, deafen and leave the channel, with their live state on the tablet.
//!
//! Talks to the Discord desktop app over its local RPC pipe (`\\.\pipe\discord-ipc-N`). Discord only
//! lets apps their own developer registered control voice (free, 2 minutes, see README "Discord"):
//! `discord.json` = `{ "client_id": "…", "client_secret": "…" }` in the deck folder. The token Discord
//! grants is cached in `discord-token.json`. Both files are personal and gitignored.
//!
//! Discord undoes RPC voice changes when the connection closes, so the deck keeps one open.

use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::Duration;

/// Values of the `{"discord": …}` step.
pub const ACTIONS: [&str; 3] = ["mute", "deafen", "leave"];
const CONFIG: &str = "discord.json";
const TOKEN: &str = "discord-token.json";
const SCOPES: [&str; 3] = ["rpc", "rpc.voice.read", "rpc.voice.write"];
const POLL: Duration = Duration::from_millis(700);
const RETRY: Duration = Duration::from_secs(5);
const RED: &str = "#FF6B5E";
const OFF: &str = "#4A5360";

#[derive(Clone)]
#[allow(clippy::struct_excessive_bools)] // mirrors Discord's own voice flags
struct Voice {
    ready: bool,
    mute: bool,
    deaf: bool,
    in_channel: bool,
    error: Option<String>,
}
const NOT_READY: Voice = Voice { ready: false, mute: false, deaf: false, in_channel: false, error: None };

static VOICE: Mutex<Voice> = Mutex::new(NOT_READY);
/// Action plus a "done" signal, so the press answers only once the new state is readable.
type Cmd = (&'static str, Sender<()>);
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

/// Runs a `{"discord": action}` step. Errors are shown on the tablet.
pub fn act(action: &str) -> Result<(), String> {
    let a = ACTIONS.iter().find(|x| **x == action).ok_or_else(|| crate::tr_with("discord.unknown_discord_action", &[&action]))?;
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
                rpc.act(a).map_err(|e| e.to_string())?;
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
}

impl Rpc {
    fn connect(client_id: &str) -> Result<Self, String> {
        for n in 0..10 {
            let Ok(pipe) = File::options().read(true).write(true).open(format!(r"\\.\pipe\discord-ipc-{n}")) else { continue };
            let mut rpc = Rpc { pipe, nonce: 0 };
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
        self.nonce += 1;
        let nonce = self.nonce.to_string();
        self.send(1, &json!({ "cmd": cmd, "args": args, "nonce": nonce }))?;
        loop {
            let (op, v) = self.recv()?;
            match op {
                2 => return Err(io::Error::other(crate::tr_with("discord.closed_connection", &[&v["message"]]))),
                3 => self.send(4, &v)?, // ping -> pong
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
        Ok(self.call("AUTHENTICATE", &json!({ "access_token": token })).map_err(|e| e.to_string())?.is_ok())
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
        }
        Ok(())
    }

    fn act(&mut self, a: &str) -> io::Result<()> {
        let v = voice().clone();
        let r = match a {
            "mute" => self.call("SET_VOICE_SETTINGS", &json!({ "mute": !(v.mute || v.deaf) }))?,
            "deafen" => self.call("SET_VOICE_SETTINGS", &json!({ "deaf": !v.deaf }))?,
            _ => self.call("SELECT_VOICE_CHANNEL", &json!({ "channel_id": null }))?,
        };
        if let Err(e) = r {
            eprintln!("Discord {a}: {e}");
        }
        Ok(())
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
    fn decorate_should_show_live_voice_state() {
        let key = |a: &str| json!({ "label": "x", "icon": "mic", "color": "#8C9EFF", "do": [{ "discord": a }] });
        let look = |a: &str| {
            let mut out = key(a);
            decorate(&key(a), &mut out);
            out
        };
        *voice() = Voice { ready: true, mute: true, deaf: false, in_channel: true, error: None };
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
