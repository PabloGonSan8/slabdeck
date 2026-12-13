//! Battery of connected Bluetooth devices, read the same way as
//! [Wireless Battery Monitor](https://github.com/PabloGonSan8/windows-wireless-battery-monitor):
//! Classic devices through `DEVPKEY_Bluetooth_Battery` (Hands-Free profile), Low Energy ones through
//! the GATT Battery service.

use windows::core::{Interface, HSTRING, IInspectable};
use windows::Devices::Bluetooth::GenericAttributeProfile::{
    GattCharacteristicUuids, GattCommunicationStatus, GattServiceUuids,
};
use windows::Devices::Bluetooth::{BluetoothCacheMode, BluetoothConnectionStatus, BluetoothDevice, BluetoothLEDevice};
use windows::Devices::Enumeration::Pnp::{PnpObject, PnpObjectType};
use windows::Devices::Enumeration::DeviceInformation;
use windows::Foundation::{IPropertyValue, PropertyType};
use windows::Storage::Streams::DataReader;
use windows_collections::IIterable;

pub struct Battery {
    pub name: String,
    pub level: u8,
    /// Icon name the tablet knows: `mouse`, `keyboard`, `headphones`, `gamepad` or `bluetooth`.
    pub kind: &'static str,
    classic: bool,
}

/// `DEVPKEY_Bluetooth_Battery`: set by Windows for classic BT headsets (Hands-Free profile).
const BATTERY_KEY: &str = "{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2";

/// `WinRT` needs COM on the calling thread; joining the process-wide `MTA` is enough for a worker thread.
pub fn init_thread() {
    // SAFETY: no preconditions; the returned cookie is deliberately leaked to keep the MTA alive.
    let _ = unsafe { windows::Win32::System::Com::CoIncrementMTAUsage() };
}

/// Slow (GATT reads go over the air): call from a background thread.
pub fn read_all() -> Vec<Battery> {
    let mut r = Vec::new();
    // Best effort: Bluetooth off or no adapter just means no devices.
    let _ = read_classic(&mut r);
    let _ = read_low_energy(&mut r);
    dedup(&mut r);
    r
}

/// Dual-mode devices show up twice (Classic + LE): keep the Classic entry.
fn dedup(r: &mut Vec<Battery>) {
    r.sort_by(|a, b| a.name.cmp(&b.name).then(b.classic.cmp(&a.classic)));
    r.dedup_by(|a, b| a.name == b.name && a.classic != b.classic);
}

fn props(names: &[&str]) -> IIterable<HSTRING> {
    names.iter().map(|s| HSTRING::from(*s)).collect::<Vec<_>>().into()
}

fn num(v: &IInspectable) -> Option<i64> {
    let p: IPropertyValue = v.cast().ok()?;
    Some(match p.Type().ok()? {
        PropertyType::UInt8 => p.GetUInt8().ok()?.into(),
        PropertyType::Int16 => p.GetInt16().ok()?.into(),
        PropertyType::UInt16 => p.GetUInt16().ok()?.into(),
        PropertyType::Int32 => p.GetInt32().ok()?.into(),
        PropertyType::UInt32 => p.GetUInt32().ok()?.into(),
        _ => return None,
    })
}

fn percent(n: i64) -> u8 {
    u8::try_from(n.clamp(0, 100)).unwrap_or(0)
}

fn read_classic(out: &mut Vec<Battery>) -> windows::core::Result<()> {
    const ADDR: &str = "System.Devices.Aep.DeviceAddress";
    let sel = BluetoothDevice::GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus::Connected)?;
    let connected = DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(&sel, &props(&[ADDR]))?.join()?;
    if connected.Size()? == 0 {
        return Ok(());
    }
    let key = HSTRING::from(BATTERY_KEY);
    let nodes = PnpObject::FindAllAsync(PnpObjectType::Device, &props(&[BATTERY_KEY]))?.join()?;
    for dev in connected {
        let Ok(mac) = dev.Properties()?.Lookup(&HSTRING::from(ADDR)).and_then(|v| v.cast::<IPropertyValue>()?.GetString())
        else {
            continue;
        };
        let mac = mac.to_string().replace(':', "").to_uppercase();
        if mac.is_empty() {
            continue;
        }
        let level = (&nodes).into_iter().find_map(|n| {
            if !n.Id().ok()?.to_string().to_uppercase().contains(&mac) {
                return None;
            }
            num(&n.Properties().ok()?.Lookup(&key).ok()?)
        });
        if let Some(level) = level {
            let name = dev.Name()?.to_string();
            // Battery via Hands-Free profile => almost always audio.
            let kind = kind_from_name(&name).unwrap_or("headphones");
            out.push(Battery { name, level: percent(level), kind, classic: true });
        }
    }
    Ok(())
}

fn read_low_energy(out: &mut Vec<Battery>) -> windows::core::Result<()> {
    const CAT: &str = "System.Devices.Aep.Bluetooth.Le.Appearance.Category";
    const SUB: &str = "System.Devices.Aep.Bluetooth.Le.Appearance.Subcategory";
    let sel = BluetoothLEDevice::GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus::Connected)?;
    let connected = DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(&sel, &props(&[CAT, SUB]))?.join()?;
    for info in connected {
        let Some(level) = read_le_level(&info.Id()?) else { continue };
        let name = info.Name()?.to_string();
        let appearance = || -> Option<&'static str> {
            let p = info.Properties().ok()?;
            if num(&p.Lookup(&HSTRING::from(CAT)).ok()?)? != 0x0F {
                return None; // 0x0F = HID
            }
            match p.Lookup(&HSTRING::from(SUB)).ok().and_then(|v| num(&v)).unwrap_or(0) {
                1 => Some("keyboard"),
                2 => Some("mouse"),
                4 => Some("gamepad"),
                _ => None,
            }
        };
        let kind = kind_from_name(&name).or_else(appearance).unwrap_or("bluetooth");
        out.push(Battery { name, level, kind, classic: false });
    }
    Ok(())
}

fn read_le_level(id: &HSTRING) -> Option<u8> {
    let dev = BluetoothLEDevice::FromIdAsync(id).ok()?.join().ok()?;
    let level = (|| {
        let svcs = dev
            .GetGattServicesForUuidWithCacheModeAsync(GattServiceUuids::Battery().ok()?, BluetoothCacheMode::Uncached)
            .ok()?
            .join()
            .ok()?;
        if svcs.Status().ok()? != GattCommunicationStatus::Success {
            return None;
        }
        let mut level = None;
        for svc in svcs.Services().ok()? {
            if level.is_none() {
                level = (|| {
                    let chars = svc
                        .GetCharacteristicsForUuidWithCacheModeAsync(
                            GattCharacteristicUuids::BatteryLevel().ok()?,
                            BluetoothCacheMode::Uncached,
                        )
                        .ok()?
                        .join()
                        .ok()?;
                    if chars.Status().ok()? != GattCommunicationStatus::Success {
                        return None;
                    }
                    let c = chars.Characteristics().ok()?.GetAt(0).ok()?;
                    let read = c.ReadValueWithCacheModeAsync(BluetoothCacheMode::Uncached).ok()?.join().ok()?;
                    if read.Status().ok()? != GattCommunicationStatus::Success {
                        return None;
                    }
                    let buf = read.Value().ok()?;
                    if buf.Length().ok()? == 0 {
                        return None;
                    }
                    Some(percent(DataReader::FromBuffer(&buf).ok()?.ReadByte().ok()?.into()))
                })();
            }
            let _ = svc.Close();
        }
        level
    })();
    let _ = dev.Close(); // release the BLE connection handle
    level
}

pub(crate) fn kind_from_name(name: &str) -> Option<&'static str> {
    let n = name.to_lowercase();
    let has = |k: &[&str]| k.iter().any(|k| n.contains(k));
    if has(&["mouse", "ratón", "raton", "mx master", "mx anywhere", "pebble"]) {
        return Some("mouse");
    }
    if has(&["keyboard", "teclado", "keys"]) {
        return Some("keyboard");
    }
    if has(&["controller", "xbox", "gamepad", "dualsense", "dualshock", "joy-con"]) {
        return Some("gamepad");
    }
    if has(&["bud", "pod", "phone", "wh-", "wf-", "head", "ear", "auricular"]) {
        return Some("headphones");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedup_should_keep_classic_entry_of_dual_mode_device() {
        let bat = |name: &str, classic| Battery { name: name.into(), level: 50, kind: "bluetooth", classic };
        let mut r = vec![bat("Buds", false), bat("Mouse", false), bat("Buds", true)];
        dedup(&mut r);
        let got: Vec<_> = r.iter().map(|b| (b.name.as_str(), b.classic)).collect();
        assert_eq!(got, [("Buds", true), ("Mouse", false)]);
    }

    #[test]
    fn kind_from_name_should_guess_common_devices() {
        assert_eq!(kind_from_name("MX Master 3S"), Some("mouse"));
        assert_eq!(kind_from_name("Xbox Wireless Controller"), Some("gamepad"));
        assert_eq!(kind_from_name("Galaxy Buds2"), Some("headphones"));
        assert_eq!(kind_from_name("Speaker"), None);
    }
}
