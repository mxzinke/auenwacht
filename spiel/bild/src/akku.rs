//! Whether the machine runs on its battery. Asked beside the game, for on a Mac the answer takes a moment.
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};
use std::time::Duration;

/// Not asked yet, no battery, on the cable, on the battery.
static STAND: AtomicU8 = AtomicU8::new(0);
static FRAGT: AtomicBool = AtomicBool::new(false);
const PAUSE: Duration = Duration::from_secs(15);

fn stand() -> u8 {
    if !FRAGT.swap(true, Relaxed) {
        let faden = std::thread::Builder::new().name("Akku".into());
        let _ = faden.spawn(|| {
            loop {
                let da = frage();
                STAND.store(1 + da.map_or(0, |zehrt| 1 + zehrt as u8), Relaxed);
                // Nobody puts one in while playing.
                if da.is_none() {
                    return;
                }
                std::thread::sleep(PAUSE);
            }
        });
    }
    STAND.load(Relaxed)
}
/// There is one in this machine.
pub fn da() -> bool {
    stand() > 1
}
/// The cable is out.
pub fn zehrt() -> bool {
    stand() == 3
}
/// None: there is no battery.
#[cfg(target_os = "macos")]
fn frage() -> Option<bool> {
    let aus = std::process::Command::new("/usr/bin/pmset").args(["-g", "batt"]).output().ok()?;
    lies_mac(&String::from_utf8_lossy(&aus.stdout))
}
#[cfg(any(target_os = "macos", test))]
fn lies_mac(t: &str) -> Option<bool> {
    t.contains("InternalBattery").then(|| t.contains("'Battery Power'"))
}
#[cfg(target_os = "windows")]
fn frage() -> Option<bool> {
    /// SYSTEM_POWER_STATUS: cable, battery, percent, saver, and two lengths of time.
    #[repr(C)]
    #[derive(Default)]
    struct Strom {
        kabel: u8,
        akku: u8,
        prozent: u8,
        spart: u8,
        noch: u32,
        voll: u32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetSystemPowerStatus(s: *mut Strom) -> i32;
    }
    let mut s = Strom::default();
    let gut = unsafe { GetSystemPowerStatus(&mut s) } != 0;
    // 128: none there, 255: unknown.
    (gut && s.akku < 128).then_some(s.kabel == 0)
}
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn frage() -> Option<bool> {
    let lies = |p: std::path::PathBuf| std::fs::read_to_string(p).unwrap_or_default();
    let alle = std::fs::read_dir("/sys/class/power_supply").ok()?;
    // A mouse has a battery too, but only that of the machine is of the kind system.
    let mut akkus = alle.flatten().map(|e| e.path()).filter(|p| lies(p.join("type")).trim() == "Battery" && lies(p.join("scope")).trim() != "Device").peekable();
    akkus.peek()?;
    Some(akkus.any(|p| lies(p.join("status")).trim() == "Discharging"))
}
#[test]
fn der_mac_sagt_woher_der_strom_kommt() {
    assert_eq!(lies_mac("Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1)\t83%; discharging; 4:10 remaining present: true"), Some(true));
    assert_eq!(lies_mac("Now drawing from 'AC Power'\n -InternalBattery-0 (id=1)\t83%; charging; present: true"), Some(false));
    assert_eq!(lies_mac("Now drawing from 'AC Power'\n"), None, "ein Mac ohne Akku");
}
