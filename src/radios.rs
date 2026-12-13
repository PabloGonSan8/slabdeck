//! PC radios on the tablet: Bluetooth and Wi-Fi on/off, like Windows' quick settings.
//!
//! - `GET  /radios`     `{"bluetooth": bool | null, "wifi": bool | null}`; `null` = no such adapter
//! - `POST /radios`     `{"kind": "bluetooth" | "wifi", "on": bool}`
//! - `GET  /radios/ui`  the tablet screen (`web/radios.html`), opened by a `"view": "radios"` key
//! - `GET  /radios/bt`  paired Bluetooth devices: `[{"id", "name", "kind", "connected", "audio"}]`
//! - `POST /radios/bt`  `{"id", "connect": bool}`; slow, so `main` runs [`connect`] on its own thread
//! - `GET  /radios/wifi` visible Wi-Fi networks: `[{"ssid", "bars", "secure", "connected"}]`
//! - `POST /radios/wifi` `{"ssid", "connect": bool, "password"?}`; 401 = needs a password (also on [`connect`]'s thread)

use serde_json::Value;
use std::io::{Cursor, Read};
use tiny_http::{Header, Method, Request, Response};

const PAGE: &str = include_str!("../web/radios.html");
const MAX_BODY: u64 = 1024;

type Res = Response<Cursor<Vec<u8>>>;

fn with_type(r: Res, ct: &str) -> Res {
    match Header::from_bytes("Content-Type", ct) {
        Ok(h) => r.with_header(h),
        Err(()) => r,
    }
}

/// Routes `/radios` and `/radios/ui`.
pub fn handle(req: &mut Request, path: &str) -> Res {
    match (req.method(), path) {
        (Method::Get, "/radios/ui") => with_type(Response::from_string(PAGE), "text/html; charset=utf-8"),
        (Method::Get, "/radios/bt") => match imp::devices() {
            Ok(v) => with_type(Response::from_string(v.to_string()), "application/json"),
            Err(e) => Response::from_string(e).with_status_code(500),
        },
        (Method::Get, "/radios/wifi") => match imp::networks() {
            Ok(v) => with_type(Response::from_string(v.to_string()), "application/json"),
            Err(e) => Response::from_string(e).with_status_code(500),
        },
        (Method::Get, "/radios") => match imp::read() {
            Ok(v) => with_type(Response::from_string(v.to_string()), "application/json"),
            Err(e) => Response::from_string(e).with_status_code(500),
        },
        (Method::Post, "/radios") => {
            let mut raw = String::new();
            let _ = req.as_reader().take(MAX_BODY).read_to_string(&mut raw);
            let v = serde_json::from_str::<Value>(&raw).unwrap_or_default();
            let (Some(kind @ ("bluetooth" | "wifi")), Some(on)) = (v["kind"].as_str(), v["on"].as_bool()) else {
                return Response::from_string("se espera {\"kind\": \"bluetooth\"|\"wifi\", \"on\": bool}").with_status_code(400);
            };
            match imp::set(kind, on) {
                Ok(()) => with_type(Response::from_string("{\"ok\":true}"), "application/json"),
                Err(e) => Response::from_string(e).with_status_code(500),
            }
        }
        _ => Response::from_string("not found").with_status_code(404),
    }
}

/// `POST /radios/bt` or `/radios/wifi`: connect or disconnect one device or network. Takes seconds: run it off
/// the HTTP loop.
pub fn connect(mut req: Request, path: &str) {
    let mut raw = String::new();
    let _ = req.as_reader().take(MAX_BODY).read_to_string(&mut raw);
    let v = serde_json::from_str::<Value>(&raw).unwrap_or_default();
    let res = if path == "/radios/wifi" {
        match (v["ssid"].as_str(), v["connect"].as_bool()) {
            (Some(ssid), Some(on)) => match imp::wifi_connect(ssid, on, v["password"].as_str()) {
                Ok(true) => with_type(Response::from_string("{\"ok\":true}"), "application/json"),
                Ok(false) => Response::from_string("password").with_status_code(401),
                Err(e) => Response::from_string(e).with_status_code(500),
            },
            _ => Response::from_string("se espera {\"ssid\": string, \"connect\": bool, \"password\"?: string}").with_status_code(400),
        }
    } else {
        match (v["id"].as_str(), v["connect"].as_bool()) {
        (Some(id), Some(on)) => match imp::connect(id, on) {
            Ok(()) => with_type(Response::from_string("{\"ok\":true}"), "application/json"),
            Err(e) => Response::from_string(e).with_status_code(500),
        },
        _ => Response::from_string("se espera {\"id\": string, \"connect\": bool}").with_status_code(400),
        }
    };
    let _ = req.respond(res);
}

#[cfg(windows)]
mod imp {
    use serde_json::{json, Value};
    use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};

    type R<T> = Result<T, String>;
    fn e(err: &windows::core::Error) -> String {
        format!("radio: {err}")
    }

    fn radios() -> R<Vec<Radio>> {
        let list = Radio::GetRadiosAsync().and_then(|op| op.join()).map_err(|x| e(&x))?;
        Ok(list.into_iter().collect())
    }

    fn kind_of(name: &str) -> RadioKind {
        if name == "wifi" { RadioKind::WiFi } else { RadioKind::Bluetooth }
    }

    /// `Some(on)` for the first adapter of that kind, `None` if there is none.
    fn state(all: &[Radio], kind: RadioKind) -> Option<bool> {
        let r = all.iter().find(|r| r.Kind().is_ok_and(|k| k == kind))?;
        Some(r.State().is_ok_and(|s| s == RadioState::On))
    }

    pub fn read() -> R<Value> {
        let all = radios()?;
        Ok(json!({ "bluetooth": state(&all, RadioKind::Bluetooth), "wifi": state(&all, RadioKind::WiFi) }))
    }

    pub fn set(name: &str, on: bool) -> R<()> {
        // Desktop apps are always allowed; this just makes Windows say so (or why not).
        if Radio::RequestAccessAsync().and_then(|op| op.join()).map_err(|x| e(&x))? != RadioAccessStatus::Allowed {
            return Err(crate::tr("radios.locked"));
        }
        let kind = kind_of(name);
        let target = if on { RadioState::On } else { RadioState::Off };
        let mut found = false;
        for r in radios()?.into_iter().filter(|r| r.Kind().is_ok_and(|k| k == kind)) {
            found = true;
            let st = r.SetStateAsync(target).and_then(|op| op.join()).map_err(|x| e(&x))?;
            if st != RadioAccessStatus::Allowed {
                return Err(crate::tr_with("radios.windows_rejected_change", &[&format!("{st:?}")]));
            }
        }
        if found { Ok(()) } else { Err(crate::tr_with("radios.no_adapter_named", &[&name])) }
    }

    // ---- paired devices -------------------------------------------------------------------------------------

    use windows::core::{Interface, HSTRING, PCWSTR};
    use windows::Devices::Bluetooth::{BluetoothCacheMode, BluetoothConnectionStatus, BluetoothDevice, BluetoothMajorClass};
    use windows::Devices::Enumeration::DeviceInformation;
    use windows::Win32::Media::Audio::{
        eAll, IConnector, IDeviceTopology, IMMDevice, IMMDeviceEnumerator, IPart, MMDeviceEnumerator, DEVICE_STATE, DEVICE_STATE_ACTIVE,
        DEVICE_STATE_UNPLUGGED,
    };
    use windows::Win32::Media::KernelStreaming::{
        IKsControl, KSIDENTIFIER, KSIDENTIFIER_0_0, KSPROPERTY_ONESHOT_DISCONNECT, KSPROPERTY_ONESHOT_RECONNECT,
        KSPROPERTY_TYPE_GET, KSPROPSETID_BtAudio,
    };
    use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL};

    thread_local! {
        // WinRT and COM need the MTA on whichever thread calls in (HTTP loop or a `connect` thread).
        static COM: () = crate::battery::init_thread();
    }

    fn kind(name: &str, dev: &BluetoothDevice) -> &'static str {
        if let Some(k) = crate::battery::kind_from_name(name) {
            return k;
        }
        match dev.ClassOfDevice().and_then(|c| c.MajorClass()) {
            Ok(BluetoothMajorClass::AudioVideo) => "headphones",
            Ok(BluetoothMajorClass::Phone) => "phone",
            Ok(BluetoothMajorClass::Peripheral) => "mouse",
            _ => "bluetooth",
        }
    }

    fn addr_hex(dev: &BluetoothDevice) -> String {
        format!("{:012x}", dev.BluetoothAddress().unwrap_or(0))
    }

    /// KS filters of Bluetooth audio drivers, as (lowercase device id, device). Their ids carry the BT address.
    /// Same trick as `ToothTray`: endpoint → topology → connected filter.
    fn audio_filters() -> Vec<(String, IMMDevice)> {
        COM.with(|()| ());
        let mut out: Vec<(String, IMMDevice)> = Vec::new();
        // SAFETY: plain COM calls on interfaces we own; the PWSTR from GetDeviceId is freed once after use.
        unsafe {
            let Ok(en) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else { return out };
            let Ok(eps) = en.EnumAudioEndpoints(eAll, DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0)) else { return out };
            for i in 0..eps.GetCount().unwrap_or(0) {
                let filter = || -> windows::core::Result<(String, IMMDevice)> {
                    let topo: IDeviceTopology = eps.Item(i)?.Activate(CLSCTX_ALL, None)?;
                    let other: IConnector = topo.GetConnector(0)?.GetConnectedTo()?;
                    let pw = other.cast::<IPart>()?.GetTopologyObject()?.GetDeviceId()?;
                    let id = pw.to_string().unwrap_or_default().to_lowercase();
                    let dev = en.GetDevice(PCWSTR(pw.0));
                    CoTaskMemFree(Some(pw.0 as *const _));
                    Ok((id, dev?))
                };
                if let Ok((id, dev)) = filter() {
                    if (id.contains("bthenum") || id.contains("bthhfenum")) && !out.iter().any(|(o, _)| *o == id) {
                        out.push((id, dev));
                    }
                }
            }
        }
        out
    }

    fn ks_oneshot(dev: &IMMDevice, connect: bool) -> windows::core::Result<()> {
        let prop = if connect { KSPROPERTY_ONESHOT_RECONNECT } else { KSPROPERTY_ONESHOT_DISCONNECT };
        let mut p = KSIDENTIFIER::default();
        p.Anonymous.Anonymous =
            KSIDENTIFIER_0_0 { Set: KSPROPSETID_BtAudio, Id: u32::try_from(prop.0).unwrap_or(0), Flags: KSPROPERTY_TYPE_GET };
        let mut n = 0u32;
        // SAFETY: `p` is a valid KSIDENTIFIER of the size passed; no output buffer is requested.
        unsafe {
            let ks: IKsControl = dev.Activate(CLSCTX_ALL, None)?;
            #[allow(clippy::cast_possible_truncation)]
            ks.KsProperty(&raw const p, size_of::<KSIDENTIFIER>() as u32, std::ptr::null_mut(), 0, &raw mut n)
        }
    }

    fn paired() -> R<Vec<(HSTRING, BluetoothDevice)>> {
        COM.with(|()| ());
        let sel = BluetoothDevice::GetDeviceSelectorFromPairingState(true).map_err(|x| e(&x))?;
        let list = DeviceInformation::FindAllAsyncAqsFilter(&sel).and_then(|op| op.join()).map_err(|x| e(&x))?;
        Ok(list
            .into_iter()
            .filter_map(|d| {
                let id = d.Id().ok()?;
                Some((id.clone(), BluetoothDevice::FromIdAsync(&id).and_then(|op| op.join()).ok()?))
            })
            .collect())
    }

    pub fn devices() -> R<Value> {
        let filters = audio_filters();
        let mut v: Vec<Value> = paired()?
            .into_iter()
            .map(|(id, dev)| {
                let name = dev.Name().map_or_else(|_| String::new(), |n| n.to_string());
                let addr = addr_hex(&dev);
                json!({
                    "id": id.to_string(),
                    "kind": kind(&name, &dev),
                    "name": name,
                    "connected": dev.ConnectionStatus().is_ok_and(|s| s == BluetoothConnectionStatus::Connected),
                    "audio": filters.iter().any(|(f, _)| f.contains(&addr)),
                })
            })
            .collect();
        v.sort_by_key(|d| (!d["connected"].as_bool().unwrap_or(false), d["name"].as_str().unwrap_or("").to_lowercase()));
        Ok(Value::Array(v))
    }

    pub fn connect(id: &str, on: bool) -> R<()> {
        COM.with(|()| ());
        let dev = BluetoothDevice::FromIdAsync(&HSTRING::from(id)).and_then(|op| op.join()).map_err(|x| e(&x))?;
        let addr = addr_hex(&dev);
        // Headsets have one filter per profile (A2DP, Hands-Free): one that answers is enough.
        let mut last = None;
        for (_, f) in audio_filters().iter().filter(|(fid, _)| fid.contains(&addr)) {
            match ks_oneshot(f, on) {
                Ok(()) => return Ok(()),
                Err(x) => last = Some(e(&x)),
            }
        }
        if let Some(err) = last {
            return Err(err);
        }
        if !on {
            return Err(crate::tr("radios.only_audio_disconnect"));
        }
        // ponytail: non-audio devices only get "paged" (uncached service query wakes the link); most of them
        // reconnect by themselves when switched on anyway. Real per-profile connect would need the driver.
        dev.GetRfcommServicesWithCacheModeAsync(BluetoothCacheMode::Uncached).and_then(|op| op.join()).map_err(|x| e(&x))?;
        Ok(())
    }

    // ---- Wi-Fi networks -------------------------------------------------------------------------------------

    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use windows::Devices::WiFi::{WiFiAccessStatus, WiFiAdapter, WiFiAvailableNetwork, WiFiConnectionStatus, WiFiReconnectionKind};
    use windows::Networking::Connectivity::NetworkAuthenticationType;
    use windows::Security::Credentials::PasswordCredential;

    static LAST_SCAN: Mutex<Option<Instant>> = Mutex::new(None);

    fn wifi_adapter() -> R<WiFiAdapter> {
        COM.with(|()| ());
        // Windows 11 also asks for location permission ("let desktop apps access your location") to list networks.
        if WiFiAdapter::RequestAccessAsync().and_then(|op| op.join()).map_err(|x| e(&x))? != WiFiAccessStatus::Allowed {
            return Err(crate::tr("radios.wifi_locked"));
        }
        let list = WiFiAdapter::FindAllAdaptersAsync().and_then(|op| op.join()).map_err(|x| e(&x))?;
        list.into_iter().next().ok_or_else(|| crate::tr_with("radios.no_adapter_named", &[&"Wi-Fi"]))
    }

    fn connected_ssid(a: &WiFiAdapter) -> Option<String> {
        let p = a.NetworkAdapter().ok()?.GetConnectedProfileAsync().ok()?.join().ok()?;
        Some(p.WlanConnectionProfileDetails().ok()?.GetConnectedSsid().ok()?.to_string())
    }

    fn secure(n: &WiFiAvailableNetwork) -> bool {
        !n.SecuritySettings()
            .and_then(|s| s.NetworkAuthenticationType())
            .is_ok_and(|t| t == NetworkAuthenticationType::None || t == NetworkAuthenticationType::Open80211)
    }

    pub fn networks() -> R<Value> {
        let a = wifi_adapter()?;
        // A scan takes seconds: refresh in the background, answer from the last report.
        if let Ok(mut last) = LAST_SCAN.lock() {
            if last.is_none_or(|t| t.elapsed() > Duration::from_secs(10)) {
                *last = Some(Instant::now());
                std::thread::spawn(|| {
                    if let Ok(a) = wifi_adapter() {
                        let _ = a.ScanAsync().and_then(|op| op.join());
                    }
                });
            }
        }
        let now = connected_ssid(&a);
        // One row per SSID (a mesh shows up once per access point), keeping the strongest signal.
        let mut seen: std::collections::BTreeMap<String, (u8, bool)> = std::collections::BTreeMap::new();
        for n in a.NetworkReport().and_then(|r| r.AvailableNetworks()).map_err(|x| e(&x))? {
            let ssid = n.Ssid().map_or_else(|_| String::new(), |s| s.to_string());
            if ssid.is_empty() {
                continue; // hidden network
            }
            let bars = n.SignalBars().unwrap_or(0);
            let row = seen.entry(ssid).or_insert((bars, secure(&n)));
            row.0 = row.0.max(bars);
        }
        if let Some(s) = &now {
            seen.entry(s.clone()).or_insert((4, true)); // connected but missing from a stale report
        }
        let mut v: Vec<Value> = seen
            .into_iter()
            .map(|(ssid, (bars, sec))| json!({ "connected": now.as_deref() == Some(ssid.as_str()), "ssid": ssid, "bars": bars, "secure": sec }))
            .collect();
        v.sort_by_key(|n| (!n["connected"].as_bool().unwrap_or(false), std::cmp::Reverse(n["bars"].as_u64().unwrap_or(0))));
        Ok(Value::Array(v))
    }

    /// `Ok(false)`: secured network with no saved profile, ask for the password.
    pub fn wifi_connect(ssid: &str, on: bool, password: Option<&str>) -> R<bool> {
        let a = wifi_adapter()?;
        if !on {
            return a.Disconnect().map(|()| true).map_err(|x| e(&x));
        }
        let n = a
            .NetworkReport()
            .and_then(|r| r.AvailableNetworks())
            .map_err(|x| e(&x))?
            .into_iter()
            .filter(|n| n.Ssid().is_ok_and(|s| s == ssid))
            .max_by_key(|n| n.SignalBars().unwrap_or(0))
            .ok_or_else(|| crate::tr_with("radios.wifi_gone", &[&ssid]))?;
        // Automatic: Windows saves the profile and reconnects by itself next time, like a paired device.
        let op = match password {
            Some(p) => {
                let cred = PasswordCredential::new().map_err(|x| e(&x))?;
                cred.SetPassword(&HSTRING::from(p)).map_err(|x| e(&x))?;
                a.ConnectWithPasswordCredentialAsync(&n, WiFiReconnectionKind::Automatic, &cred)
            }
            None => a.ConnectAsync(&n, WiFiReconnectionKind::Automatic),
        };
        let st = op.and_then(|op| op.join()).and_then(|r| r.ConnectionStatus()).map_err(|x| e(&x))?;
        match st {
            WiFiConnectionStatus::Success => Ok(true),
            WiFiConnectionStatus::InvalidCredential if password.is_some() => Err(crate::tr("radios.wrong_password")),
            _ if password.is_none() && secure(&n) => Ok(false),
            _ => Err(crate::tr_with("radios.windows_rejected_change", &[&format!("{st:?}")])),
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use serde_json::Value;
    pub fn read() -> Result<Value, String> {
        Err(crate::tr("radios.bluetooth_wifi_only"))
    }
    pub fn set(_: &str, _: bool) -> Result<(), String> {
        read().map(drop)
    }
    pub fn devices() -> Result<Value, String> {
        read()
    }
    pub fn connect(_: &str, _: bool) -> Result<(), String> {
        read().map(drop)
    }
    pub fn networks() -> Result<Value, String> {
        read()
    }
    pub fn wifi_connect(_: &str, _: bool, _: Option<&str>) -> Result<bool, String> {
        read().map(|_| true)
    }
}

#[cfg(test)]
mod tests {
    /// Reads this PC's adapters (changes nothing): `cargo test radios -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs real Windows radios"]
    fn read_should_report_both_kinds() {
        let v = super::imp::read().unwrap_or_default();
        println!("{v}");
        assert!(v.get("bluetooth").is_some() && v.get("wifi").is_some());
    }

    /// Lists paired devices and the BT audio filters (changes nothing): `cargo test bt_list -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs real paired Bluetooth devices"]
    fn bt_list_should_return_array() {
        let v = super::imp::devices().unwrap_or_default();
        println!("{v:#}");
        assert!(v.is_array());
    }

    /// Lists visible Wi-Fi networks (changes nothing): `cargo test wifi_list -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs a real Wi-Fi adapter"]
    fn wifi_list_should_return_array() {
        let v = super::imp::networks();
        println!("{v:#?}");
        assert!(v.is_ok_and(|v| v.is_array()));
    }
}
