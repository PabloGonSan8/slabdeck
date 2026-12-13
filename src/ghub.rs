//! Logitech G HUB on the tablet: DPI, polling rate and lighting brightness.
//!
//! G HUB has no public API, but its agent (`lghub_agent.exe`) serves its own UI over a local websocket,
//! `ws://127.0.0.1:9010` (subprotocol `json`). Messages are `{msgId, verb: GET|SET, path, payload?}`; the paths
//! below were read from G HUB's `resources\app.asar`. Undocumented: a G HUB update may rename them.
//!
//! - `GET  /ghub`     `{"mouse": {name, levels, active, rate, rates} | null, "lights": [{id, name, brightness}]}`
//! - `POST /ghub`     `{"dpi": 1600}` | `{"rate": 1000}` | `{"id": "dev00000000", "brightness": 0-100}`
//! - `GET  /ghub/ui`  the tablet screen (`web/ghub.html`), opened by a `"view": "ghub"` key

use serde_json::{json, Value};
use std::io::{Cursor, Read};
use std::net::TcpStream;
use std::time::Duration;
use tiny_http::{Header, Method, Request, Response};
use tungstenite::client::IntoClientRequest;
use tungstenite::Message;

const PAGE: &str = include_str!("../web/ghub.html");
const AGENT: &str = "127.0.0.1:9010";
const MAX_BODY: u64 = 4 * 1024;

type Res = Response<Cursor<Vec<u8>>>;

fn with_type(r: Res, ct: &str) -> Res {
    match Header::from_bytes("Content-Type", ct) {
        Ok(h) => r.with_header(h),
        Err(()) => r,
    }
}

/// Routes `/ghub` and `/ghub/ui`.
pub fn handle(req: &mut Request, path: &str) -> Res {
    let out = match (req.method(), path) {
        (Method::Get, "/ghub/ui") => return with_type(Response::from_string(PAGE), "text/html; charset=utf-8"),
        (Method::Get, "/ghub") => read(),
        (Method::Post, "/ghub") => {
            let mut raw = String::new();
            let _ = req.as_reader().take(MAX_BODY).read_to_string(&mut raw);
            serde_json::from_str::<Value>(&raw).map_err(|_| crate::tr("common.invalid_json")).and_then(|v| set(&v)).and_then(|()| read())
        }
        _ => return Response::from_string("not found").with_status_code(404),
    };
    match out {
        Ok(v) => with_type(Response::from_string(v.to_string()), "application/json"),
        Err(e) => Response::from_string(e).with_status_code(502),
    }
}

/// One websocket round: sends every `(verb, path, payload)` and returns the payloads in the same order.
fn call(msgs: &[(&str, &str, Value)]) -> Result<Vec<Value>, String> {
    let closed = |_| crate::tr("ghub.not_open");
    let stream = TcpStream::connect_timeout(&AGENT.parse().map_err(|_| "bad address")?, Duration::from_secs(1)).map_err(closed)?;
    stream.set_read_timeout(Some(Duration::from_secs(3))).map_err(|e| e.to_string())?;
    let mut req = format!("ws://{AGENT}").into_client_request().map_err(|e| e.to_string())?;
    req.headers_mut().insert("Sec-WebSocket-Protocol", "json".parse().map_err(|_| "bad header")?);
    let (mut ws, _) = tungstenite::client(req, stream).map_err(|e| format!("G HUB: {e}"))?;
    for (i, (verb, path, payload)) in msgs.iter().enumerate() {
        let mut m = json!({ "msgId": i.to_string(), "verb": verb, "path": path });
        if !payload.is_null() {
            m["payload"] = payload.clone(); // G HUB never answers a message with `"payload": null`
        }
        ws.send(Message::text(m.to_string())).map_err(|e| format!("G HUB: {e}"))?;
    }
    let mut out = vec![Value::Null; msgs.len()];
    let mut left = msgs.len();
    while left > 0 {
        let Message::Text(t) = ws.read().map_err(|e| crate::tr_with("ghub.not_answering", &[&e]))? else { continue };
        let mut v: Value = serde_json::from_str(&t).unwrap_or_default();
        let Some(i) = v["msgId"].as_str().and_then(|s| s.parse::<usize>().ok()).filter(|&i| i < out.len()) else {
            continue; // the greeting (OPTIONS) and pushed events
        };
        if v["result"]["code"] != "SUCCESS" {
            return Err(format!("G HUB {}: {}", msgs[i].1, v["result"]["what"].as_str().unwrap_or("error")));
        }
        out[i] = v["payload"].take();
        left -= 1;
    }
    let _ = ws.close(None);
    Ok(out)
}

fn get(path: &str) -> Result<Value, String> {
    call(&[("GET", path, Value::Null)]).map(|mut v| v.swap_remove(0))
}

/// Id of the mouse-settings card (DPI table, polling rate) that the active profile assigns to `slot_prefix`.
fn mouse_card_id(profiles: &Value, active: &str, slot_prefix: &str) -> Option<String> {
    let slot = format!("{slot_prefix}_mouse_settings");
    profiles["profiles"]
        .as_array()?
        .iter()
        .find(|p| p["id"] == active)?["assignments"]
        .as_array()?
        .iter()
        .find(|a| a["slotId"] == slot.as_str())?["cardId"]
        .as_str()
        .map(str::to_owned)
}

/// The first connected mouse and its settings card.
fn mouse(devices: &[Value]) -> Result<Option<(&Value, Value)>, String> {
    let Some(dev) = devices.iter().find(|d| d["deviceType"] == "MOUSE") else { return Ok(None) };
    let [profiles, active] = <[Value; 2]>::try_from(call(&[("GET", "/profiles", Value::Null), ("GET", "/profile/active", Value::Null)])?)
        .map_err(|_| crate::tr("ghub.incomplete_reply"))?;
    let id = mouse_card_id(&profiles, active["id"].as_str().unwrap_or(""), dev["slotPrefix"].as_str().unwrap_or(""))
        .ok_or_else(|| crate::tr("ghub.profile_no_mouse"))?;
    let card = call(&[("GET", "/card", json!({ "id": id }))])?.swap_remove(0);
    Ok(Some((dev, card)))
}

fn devices() -> Result<Vec<Value>, String> {
    let list = get("/devices/list")?;
    Ok(list["deviceInfos"].as_array().into_iter().flatten().filter(|d| d["state"] == "ACTIVE").cloned().collect())
}

fn read() -> Result<Value, String> {
    let devs = devices()?;
    let lit: Vec<&Value> = devs.iter().filter(|d| d["capabilities"]["lightingSupport"].is_object()).collect();
    let paths: Vec<String> = lit.iter().map(|d| format!("/lighting/{}/brightness", d["id"].as_str().unwrap_or(""))).collect();
    let bright = call(&paths.iter().map(|p| ("GET", p.as_str(), Value::Null)).collect::<Vec<_>>())?;
    let lights: Vec<Value> = lit
        .iter()
        .zip(&bright)
        .map(|(d, b)| json!({ "id": d["id"], "name": d["displayName"], "brightness": (b["value"].as_f64().unwrap_or(0.0) * 100.0).round() }))
        .collect();
    let mouse = match mouse(&devs)? {
        None => Value::Null,
        Some((dev, card)) => {
            let rates = get(&format!("/mouse/{}/info", dev["id"].as_str().unwrap_or("")))?["reportRates"]["rates"].take();
            let ms = &card["mouseSettings"];
            json!({ "name": dev["displayName"], "levels": ms["dpiTable"]["levels"], "active": ms["dpiTable"]["activeDpi"],
                    "rate": ms["reportRate"]["value"], "rates": rates })
        }
    };
    Ok(json!({ "mouse": mouse, "lights": lights }))
}

fn set(v: &Value) -> Result<(), String> {
    if let (Some(id), Some(b)) = (v["id"].as_str(), v["brightness"].as_f64()) {
        let path = format!("/lighting/{id}/brightness");
        return call(&[("SET", &path, json!({ "value": b.clamp(0.0, 100.0) / 100.0 }))]).map(drop);
    }
    let devs = devices()?;
    let (_, mut card) = mouse(&devs)?.ok_or_else(|| crate::tr("ghub.no_logitech_mouse"))?;
    let ms = &mut card["mouseSettings"];
    if let Some(dpi) = v["dpi"].as_u64() {
        ms["dpiTable"]["activeDpi"] = json!(dpi);
    } else if let Some(rate) = v["rate"].as_u64() {
        ms["reportRate"]["value"] = json!(rate);
    } else {
        return Err(crate::tr("ghub.dpi_rate_brightness"));
    }
    if let Some(o) = card.as_object_mut() {
        o.remove("@type"); // ponytail: sent back as read minus the type tag, which is what was tested against G HUB
    }
    call(&[("SET", "/card", card)]).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_card_should_come_from_the_active_profile() {
        let p = json!({ "profiles": [
            { "id": "a", "assignments": [{ "slotId": "g502hero_mouse_settings", "cardId": "card-a" }] },
            { "id": "b", "assignments": [{ "slotId": "g502hero_g5_m1", "cardId": "x" },
                                         { "slotId": "g502hero_mouse_settings", "cardId": "card-b" }] } ] });
        assert_eq!(mouse_card_id(&p, "b", "g502hero").as_deref(), Some("card-b"));
        assert_eq!(mouse_card_id(&p, "b", "g305"), None);
        assert_eq!(mouse_card_id(&p, "zz", "g502hero"), None);
    }

    /// Needs G HUB running: `cargo test ghub -- --ignored`. Writes back the values it read, so nothing changes.
    #[test]
    #[ignore = "needs G HUB"]
    fn should_read_and_rewrite_real_ghub() {
        let v = read().expect("G HUB answers");
        println!("{v:#}");
        let m = &v["mouse"];
        if m.is_object() {
            set(&json!({ "dpi": m["active"] })).expect("dpi");
            set(&json!({ "rate": m["rate"] })).expect("rate");
        }
        for l in v["lights"].as_array().into_iter().flatten() {
            set(&json!({ "id": l["id"], "brightness": l["brightness"] })).expect("brightness");
        }
        assert_eq!(read().expect("G HUB answers again"), v);
    }
}
