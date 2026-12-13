//! Volume mixer on the tablet: master + one fader per app playing sound, like Windows' mixer.
//!
//! - `GET  /mixer`     `{"master": {vol, mute}, "apps": [{id, name, vol, mute}]}`, vol 0-100
//! - `POST /mixer`     `{"id": "discord.exe" | null (master), "vol"?: 0-100, "mute"?: bool}`
//! - `GET  /mixer/ui`  the tablet screen (`web/mixer.html`), opened by a `"view": "mixer"` key
//!
//! Apps are grouped by executable (Chrome or Discord open several audio sessions), so `id` is the
//! lowercase exe name, or `"system"` for Windows' system sounds.

use serde_json::{json, Value};
use std::io::{Cursor, Read};
use tiny_http::{Header, Method, Request, Response};

const PAGE: &str = include_str!("../web/mixer.html");
const MAX_BODY: u64 = 4 * 1024;

type Res = Response<Cursor<Vec<u8>>>;

fn with_type(r: Res, ct: &str) -> Res {
    match Header::from_bytes("Content-Type", ct) {
        Ok(h) => r.with_header(h),
        Err(()) => r,
    }
}

/// Routes `/mixer` and `/mixer/ui`.
pub fn handle(req: &mut Request, path: &str) -> Res {
    match (req.method(), path) {
        (Method::Get, "/mixer/ui") => with_type(Response::from_string(PAGE), "text/html; charset=utf-8"),
        (Method::Get, "/mixer") => match imp::read() {
            Ok(v) => with_type(Response::from_string(v.to_string()), "application/json"),
            Err(e) => Response::from_string(e).with_status_code(500),
        },
        (Method::Post, "/mixer") => {
            let mut raw = String::new();
            let _ = req.as_reader().take(MAX_BODY).read_to_string(&mut raw);
            let Ok(v) = serde_json::from_str::<Value>(&raw) else {
                return Response::from_string(crate::tr("common.invalid_json")).with_status_code(400);
            };
            let vol = v["vol"].as_u64().map(|x| u8::try_from(x.min(100)).unwrap_or(100));
            match imp::set(v["id"].as_str(), vol, v["mute"].as_bool()) {
                Ok(()) => with_type(Response::from_string("{\"ok\":true}"), "application/json"),
                Err(e) => Response::from_string(e).with_status_code(500),
            }
        }
        _ => Response::from_string("not found").with_status_code(404),
    }
}

/// `"chrome.exe"` → `"Chrome"`, for apps that don't name their audio session.
fn pretty(exe: &str) -> String {
    let stem = exe.len().checked_sub(4).filter(|&n| exe[n..].eq_ignore_ascii_case(".exe")).map_or(exe, |n| &exe[..n]);
    if stem.eq_ignore_ascii_case("msedge") {
        return "Edge".into();
    }
    let mut c = stem.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

fn pct(v: f32) -> u8 {
    // ponytail: scalar is 0.0-1.0 by contract; clamp anyway, a driver once reported 1.0000001
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let p = (v.clamp(0.0, 1.0) * 100.0).round() as u8;
    p
}

#[cfg(windows)]
mod imp {
    use super::{json, pct, pretty, Value};
    use windows::core::{Interface, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, S_OK};
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eMultimedia, eRender, AudioSessionStateExpired, IAudioSessionControl2, IAudioSessionManager2, IMMDevice,
        IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    type R<T> = Result<T, String>;
    fn e(err: &windows::core::Error) -> String {
        format!("audio: {err}")
    }

    thread_local! {
        // Once per thread (the HTTP loop); if the thread already has COM, the existing apartment works too.
        static COM: () = { let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }; };
    }

    fn device() -> R<IMMDevice> {
        COM.with(|()| ());
        unsafe {
            let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|x| e(&x))?;
            en.GetDefaultAudioEndpoint(eRender, eMultimedia).map_err(|x| e(&x))
        }
    }

    fn endpoint(dev: &IMMDevice) -> R<IAudioEndpointVolume> {
        unsafe { dev.Activate(CLSCTX_ALL, None) }.map_err(|x| e(&x))
    }

    fn exe_name(pid: u32) -> Option<String> {
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut buf = [0u16; 512];
            let mut len = u32::try_from(buf.len()).ok()?;
            let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &raw mut len);
            let _ = CloseHandle(h);
            r.ok()?;
            let path = String::from_utf16_lossy(buf.get(..len as usize)?);
            path.rsplit('\\').next().map(str::to_owned)
        }
    }

    fn display_name(c: &IAudioSessionControl2) -> Option<String> {
        unsafe {
            let p = c.GetDisplayName().ok()?;
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as *const _));
            s.filter(|s| !s.trim().is_empty() && !s.starts_with('@')) // "@%SystemRoot%\..." = resource ref, not a name
        }
    }

    /// Live sessions of the default output as (id, name, volume control).
    fn sessions(dev: &IMMDevice) -> R<Vec<(String, String, ISimpleAudioVolume)>> {
        let mut out = Vec::new();
        unsafe {
            let mgr: IAudioSessionManager2 = dev.Activate(CLSCTX_ALL, None).map_err(|x| e(&x))?;
            let list = mgr.GetSessionEnumerator().map_err(|x| e(&x))?;
            for i in 0..list.GetCount().map_err(|x| e(&x))? {
                let Ok(c) = list.GetSession(i).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue };
                if c.GetState().is_ok_and(|s| s == AudioSessionStateExpired) {
                    continue;
                }
                let Ok(vol) = c.cast::<ISimpleAudioVolume>() else { continue };
                let (id, name) = if c.IsSystemSoundsSession() == S_OK {
                    ("system".to_owned(), crate::tr("mixer.system_sounds"))
                } else {
                    let Some(exe) = c.GetProcessId().ok().and_then(exe_name) else { continue };
                    let name = display_name(&c).unwrap_or_else(|| pretty(&exe));
                    (exe.to_lowercase(), name)
                };
                out.push((id, name, vol));
            }
        }
        Ok(out)
    }

    pub fn read() -> R<Value> {
        let dev = device()?;
        let ep = endpoint(&dev)?;
        let master = unsafe {
            json!({ "vol": pct(ep.GetMasterVolumeLevelScalar().map_err(|x| e(&x))?),
                    "mute": ep.GetMute().map_err(|x| e(&x))?.as_bool() })
        };
        let mut apps: Vec<Value> = Vec::new();
        for (id, name, v) in sessions(&dev)? {
            if apps.iter().any(|a| a["id"] == id.as_str()) {
                continue; // same app, another session: show it once
            }
            let (vol, mute) = unsafe { (v.GetMasterVolume(), v.GetMute()) };
            let (Ok(vol), Ok(mute)) = (vol, mute) else { continue };
            apps.push(json!({ "id": id, "name": name, "vol": pct(vol), "mute": mute.as_bool() }));
        }
        // apps alphabetically, system sounds last (as in Windows)
        apps.sort_by_key(|a| (a["id"] == "system", a["name"].as_str().unwrap_or("").to_lowercase()));
        Ok(json!({ "master": master, "apps": apps }))
    }

    pub fn set(id: Option<&str>, vol: Option<u8>, mute: Option<bool>) -> R<()> {
        let dev = device()?;
        let level = vol.map(|v| f32::from(v) / 100.0);
        unsafe {
            if let Some(id) = id {
                for (_, _, v) in sessions(&dev)?.into_iter().filter(|(sid, _, _)| sid == id) {
                    if let Some(l) = level {
                        v.SetMasterVolume(l, std::ptr::null()).map_err(|x| e(&x))?;
                    }
                    if let Some(m) = mute {
                        v.SetMute(m, std::ptr::null()).map_err(|x| e(&x))?;
                    }
                }
            } else {
                let ep = endpoint(&dev)?;
                if let Some(l) = level {
                    ep.SetMasterVolumeLevelScalar(l, std::ptr::null()).map_err(|x| e(&x))?;
                }
                if let Some(m) = mute {
                    ep.SetMute(m, std::ptr::null()).map_err(|x| e(&x))?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Value;
    pub fn read() -> Result<Value, String> {
        Err(crate::tr("mixer.only_works"))
    }
    pub fn set(_: Option<&str>, _: Option<u8>, _: Option<bool>) -> Result<(), String> {
        read().map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pretty_should_strip_exe_and_capitalize() {
        assert_eq!(pretty("chrome.exe"), "Chrome");
        assert_eq!(pretty("Spotify.EXE"), "Spotify");
        assert_eq!(pretty("msedge.exe"), "Edge");
        assert_eq!(pretty("a"), "A");
        assert_eq!(pretty(""), "");
    }

    #[test]
    fn pct_should_clamp_and_round() {
        assert_eq!(pct(0.625), 63);
        assert_eq!(pct(1.000_001), 100);
        assert_eq!(pct(-0.1), 0);
    }
}
