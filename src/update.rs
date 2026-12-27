//! Auto update: cek rilis terbaru di GitHub, unduh installernya, cocokkan SHA-256, lalu pasang senyap.
use crate::Msg;
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}, process::Command, thread, time::Duration};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use tao::event_loop::EventLoopProxy;
use windows::core::HSTRING;
use windows::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};
use windows::Win32::System::Com::{CoInitializeEx, Urlmon::URLDownloadToFileW, COINIT_MULTITHREADED};

const ASSET: &str = "MadNotch-Setup.exe";
/// Versi yang gagal terpasang tidak dicoba terus-menerus.
const MAX_TRIES: u32 = 3;

/// Mengikuti sakelar "Automatic updates" di Customize; baru aktif setelah UI melapor.
pub static ENABLED: AtomicBool = AtomicBool::new(false);

fn api() -> String {
    #[cfg(feature = "devport")]
    if let Ok(u) = std::env::var("MADNOTCH_TEST_API") {
        return u;
    }
    "https://api.github.com/repos/madriztra/MadNotch/releases/latest".into()
}

fn trusted(url: &str) -> bool {
    cfg!(feature = "devport") || url.starts_with("https://github.com/madriztra/MadNotch/releases/download/")
}

fn version(s: &str) -> Option<[u32; 3]> {
    let mut it = s.trim_start_matches('v').split('.').map(|x| x.parse().ok());
    let v = [it.next()??, it.next()??, it.next()??];
    it.next().is_none().then_some(v)
}

fn sha256(data: &[u8]) -> Option<String> {
    let mut h = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut h) }.ok().ok()?;
    Some(h.iter().map(|b| format!("{b:02x}")).collect())
}

fn download(url: &str, to: &Path) -> Option<Vec<u8>> {
    let _ = fs::remove_file(to);
    unsafe { URLDownloadToFileW(None, &HSTRING::from(url), &HSTRING::from(to), 0, None) }.ok()?;
    fs::read(to).ok()
}

fn tries(dir: &Path, tag: &str) -> u32 {
    let s = fs::read_to_string(dir.join("tried")).unwrap_or_default();
    s.split_once(' ').filter(|(t, _)| *t == tag).and_then(|(_, n)| n.parse().ok()).unwrap_or(0)
}

/// Mengembalikan installer yang sudah terverifikasi bila ada versi yang lebih baru.
fn check(dir: &Path) -> Option<(PathBuf, String)> {
    fs::create_dir_all(dir).ok()?;
    // Parameter waktu mencegah jawaban lama dari cache Windows.
    let now = std::time::UNIX_EPOCH.elapsed().ok()?.as_secs();
    let j: Value = serde_json::from_slice(&download(&format!("{}?t={now}", api()), &dir.join("latest.json"))?).ok()?;
    let tag = j["tag_name"].as_str()?;
    if version(tag)? <= version(env!("CARGO_PKG_VERSION"))? || tries(dir, tag) >= MAX_TRIES {
        return None;
    }
    let a = j["assets"].as_array()?.iter().find(|a| a["name"] == ASSET)?;
    let url = a["browser_download_url"].as_str().filter(|u| trusted(u))?;
    let want = a["digest"].as_str()?.strip_prefix("sha256:")?;
    let exe = dir.join(ASSET);
    let data = download(url, &exe)?;
    if !sha256(&data)?.eq_ignore_ascii_case(want) {
        let _ = fs::remove_file(&exe);
        return None;
    }
    Some((exe, tag.to_string()))
}

pub fn start(proxy: EventLoopProxy<Msg>, dir: PathBuf) {
    thread::spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        // Biarkan aplikasi selesai menyala dulu.
        thread::sleep(Duration::from_secs(if cfg!(feature = "devport") { 4 } else { 20 }));
        loop {
            if ENABLED.load(Relaxed) {
                if let Some((exe, tag)) = check(&dir) {
                    if proxy.send_event(Msg::Update(exe, tag)).is_err() {
                        return;
                    }
                }
            }
            thread::sleep(Duration::from_secs(6 * 3600));
        }
    });
}

/// Installer menutup aplikasi ini, menimpa filenya, lalu membukanya lagi.
pub fn install(exe: &Path, tag: &str) {
    if let Some(dir) = exe.parent() {
        let _ = fs::write(dir.join("tried"), format!("{tag} {}", tries(dir, tag) + 1));
    }
    let _ = Command::new(exe).args(["/S", "/update"]).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        assert!(version("v1.10.0") > version("1.9.9"));
        assert!(version("1.1.0") == version("v1.1.0"));
        assert!(version("v1.2").is_none() && version("v1.2.0-beta").is_none() && version("1.2.3.4").is_none());
    }

    #[test]
    fn hash_matches_known_value() {
        assert_eq!(sha256(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
