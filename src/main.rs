#![windows_subsystem = "windows"]

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sysinfo::{ProcessesToUpdate, System};

const GAME_LAUNCHER_EXE: &str = "PlayGTAV.exe";
const REG_SUBKEY: &str = r"SOFTWARE\WOW6432Node\Rockstar Games\GTAV Enhanced";

/// Temps max passé côté launcher (connexion, màj) avant abandon : 20 min.
const MAX_STARTUP_WAIT_SECS: u64 = 1200;
const STARTUP_CHECK_INTERVAL_SECS: u64 = 1;
const RUNNING_CHECK_INTERVAL_SECS: u64 = 3;
/// 6 * 3 s = 18 s sans jeu ni launcher avant de considérer la session terminée.
const MAX_CONSECUTIVE_MISSES: u32 = 6;
/// En phase 1 : 30 s sans launcher ni jeu = l'utilisateur a fermé le launcher.
const MAX_STARTUP_MISSES: u32 = 30;

fn log(msg: &str) {
    if let Ok(mut p) = std::env::var("TEMP") {
        p.push_str("\\gtav_tracker.log");
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&p) {
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let _ = writeln!(f, "[{}] {}", ts, msg);
        }
    }
}

fn is_game_process(name: &str) -> bool {
    let l = name.to_lowercase();
    l == "gta5_enhanced.exe"
        || l == "gta5_enhanced_be.exe"
        || l == "gta5_enhanced"
        || l == "gta5_enhanced_be"
}

/// Processus de la chaîne de lancement (PlayGTAV -> Rockstar Launcher).
fn is_launcher_process(name: &str) -> bool {
    let l = name.to_lowercase();
    l == "playgtav.exe"
        || l == "launcher.exe"
        || l == "launcherpatcher.exe"
        || l == "playgtav"
        || l == "launcher"
        || l == "launcherpatcher"
}

/// (jeu présent, launcher présent)
fn scan(system: &mut System) -> (bool, bool) {
    system.refresh_processes(ProcessesToUpdate::All, true);
    let (mut game, mut launcher) = (false, false);
    for p in system.processes().values() {
        let n = p.name().to_string_lossy();
        game |= is_game_process(&n);
        launcher |= is_launcher_process(&n);
    }
    (game, launcher)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Lit InstallFolder (REG_SZ) via RegGetValueW : Unicode correct, pas de processus enfant.
fn install_folder_from_registry() -> Option<PathBuf> {
    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(
            hkey: isize,
            subkey: *const u16,
            value: *const u16,
            flags: u32,
            ty: *mut u32,
            data: *mut u16,
            len: *mut u32,
        ) -> i32;
    }
    const HKEY_LOCAL_MACHINE: isize = 0x8000_0002u32 as i32 as isize;
    const RRF_RT_REG_SZ: u32 = 0x2;
    let (key, value) = (wide(REG_SUBKEY), wide("InstallFolder"));
    let mut buf = vec![0u16; 1024];
    let mut len = (buf.len() * 2) as u32;
    // SAFETY: chaînes terminées par 0, buffer de `len` octets valide pendant l'appel.
    let rc = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr(),
            &mut len,
        )
    };
    if rc != 0 {
        return None;
    }
    let chars = (len as usize / 2).saturating_sub(1); // retire le 0 final
    Some(PathBuf::from(String::from_utf16_lossy(&buf[..chars])))
        .filter(|p| !p.as_os_str().is_empty())
}

/// Ordre : 1er argument (chemin de PlayGTAV.exe ou du dossier du jeu)
/// -> PlayGTAV.exe à côté du wrapper -> dossier d'installation lu dans le registre.
fn resolve_launcher() -> Option<PathBuf> {
    let to_exe = |p: PathBuf| {
        if p.is_dir() {
            p.join(GAME_LAUNCHER_EXE)
        } else {
            p
        }
    };
    let arg = std::env::args()
        .nth(1)
        .map(|a| a.trim().trim_matches('"').to_string())
        .filter(|a| !a.is_empty());
    let next_to_self = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    arg.map(PathBuf::from)
        .into_iter()
        .chain(next_to_self)
        .chain(install_folder_from_registry())
        .map(to_exe)
        .find(|p| p.is_file())
}

fn show_error(msg: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: *mut u8, text: *const u16, caption: *const u16, flags: u32) -> i32;
    }
    let (text, caption) = (wide(msg), wide("GTA V Hydra Tracker"));
    // SAFETY: chaînes UTF-16 terminées par 0, vivantes pendant l'appel. 0x10 = MB_ICONERROR.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10) };
}

fn launch_game() -> bool {
    let Some(target) = resolve_launcher() else {
        log("PlayGTAV.exe not found (argument, wrapper folder, registry).");
        show_error(
            "PlayGTAV.exe introuvable / not found.\n\n\
             Indiquez le dossier du jeu en argument dans Hydra, ou placez ce wrapper \
             dans le dossier de GTA V Enhanced.\n\
             Pass the game folder as a launch argument in Hydra, or put this wrapper \
             in the GTA V Enhanced folder.",
        );
        return false;
    };
    log(&format!("Launching: {}", target.display()));

    let mut cmd = Command::new(&target);
    if let Some(dir) = target.parent() {
        cmd.current_dir(dir);
    }
    match cmd.spawn() {
        Ok(_) => true,
        Err(e) => {
            log(&format!("Failed to launch: {}", e));
            show_error(&format!(
                "Impossible de lancer / Failed to launch:\n{}\n\n{}",
                target.display(),
                e
            ));
            false
        }
    }
}

fn main() {
    log("=== GTAV Tracker Started ===");
    let mut system = System::new();

    // Si le jeu tourne déjà, on ne relance rien : on surveille directement.
    if !scan(&mut system).0 && !launch_game() {
        log("=== GTAV Tracker Exited (launch failed) ===");
        return;
    }

    // Phase 1 : on reste vivant tant que le launcher Rockstar est ouvert (connexion, màj),
    // jusqu'à l'apparition de GTA5_Enhanced.exe.
    log("Phase 1: waiting for GTA5_Enhanced.exe...");
    let mut detected = false;
    let mut misses = 0;
    for _ in 0..(MAX_STARTUP_WAIT_SECS / STARTUP_CHECK_INTERVAL_SECS) {
        thread::sleep(Duration::from_secs(STARTUP_CHECK_INTERVAL_SECS));
        let (game, launcher) = scan(&mut system);
        if game {
            detected = true;
            break;
        }
        misses = if launcher { 0 } else { misses + 1 };
        if misses >= MAX_STARTUP_MISSES {
            log("Launcher closed before game started. Exiting.");
            return;
        }
    }
    if !detected {
        log("Timeout: game not detected. Exiting.");
        return;
    }
    log("Game detected. Phase 2: monitoring.");

    // Phase 2 : session de jeu, avec debounce.
    let mut misses = 0;
    loop {
        thread::sleep(Duration::from_secs(RUNNING_CHECK_INTERVAL_SECS));
        if scan(&mut system).0 {
            misses = 0;
        } else {
            misses += 1;
            log(&format!(
                "Game not found ({}/{})",
                misses, MAX_CONSECUTIVE_MISSES
            ));
            if misses >= MAX_CONSECUTIVE_MISSES {
                break;
            }
        }
    }
    log("=== GTAV Tracker Exited ===");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_names() {
        assert!(is_game_process("GTA5_Enhanced.exe"));
        assert!(is_game_process("gta5_enhanced_be.exe"));
        assert!(!is_game_process("PlayGTAV.exe"));
        assert!(!is_game_process("gtav_tracker.exe"));
        assert!(is_launcher_process("Launcher.exe"));
        assert!(is_launcher_process("PlayGTAV.exe"));
        assert!(!is_launcher_process("notepad.exe"));
    }

    #[test]
    fn registry_lookup_returns_existing_folder_when_installed() {
        // Sans GTA V installé (ex. CI) : None. Avec : un dossier qui existe.
        if let Some(p) = install_folder_from_registry() {
            eprintln!("registry InstallFolder = {}", p.display());
            assert!(p.is_dir(), "{}", p.display());
        }
    }
}
