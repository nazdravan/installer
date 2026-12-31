//! OpenGL software (Mesa llvmpipe) pentru calculatoarele fără driver video.
//!
//! Dosarul `soft-gl` de lângă program conține `opengl32.dll` și `libgallium_wgl.dll` din Mesa,
//! plus o copie a programului. Dacă OpenGL-ul sistemului nu merge (driver „Standard VGA”,
//! mașini virtuale), se pornește copia. Pe calculatoarele cu driver bun Mesa nu este folosit,
//! pentru că e mai lent.
//!
//! De ce o copie: programul e legat static de `opengl32.dll`, pe care Windows îl caută întâi în
//! mapa executabilului. Pornit din altă mapă, ar primi `opengl32.dll` din sistem, iar Mesa
//! încărcat pe lângă el nu vede contextul creat de celălalt („Reading GL_VERSION failed”).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Modul software (pus de `relaunch`, din linia de comandă sau de utilizator).
const ENV: &str = "CANGURUL_SOFTWARE_GL";
const ARG: &str = "--software-gl";
/// Mesa e încărcat înainte de `main`, deci driverul lui se alege din mediul primit la pornire.
const DRIVER_ENV: &str = "GALLIUM_DRIVER";
const DIR: &str = "soft-gl";
const EXE: &str = "Instalator.exe";

/// Rulează copia din `soft-gl`?
fn is_copy(exe_dir: &Path) -> bool {
    exe_dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case(DIR)) && exe_dir.join("opengl32.dll").is_file()
}

/// Mapa stick-ului: cea a programului sau, pentru copia din `soft-gl`, cea de deasupra.
pub fn stick_dir(exe_dir: &Path) -> PathBuf {
    match exe_dir.parent() {
        Some(parent) if is_copy(exe_dir) => parent.to_path_buf(),
        _ => exe_dir.to_path_buf(),
    }
}

/// Programul folosește deja Mesa.
pub fn active(exe_dir: &Path) -> bool {
    is_copy(exe_dir) && std::env::var_os(ENV).is_some() && std::env::var_os(DRIVER_ENV).is_some()
}

/// S-a cerut modul software; copia pornită direct cu dublu-click îl cere și ea.
pub fn requested(exe_dir: &Path) -> bool {
    is_copy(exe_dir) || std::env::var_os(ENV).is_some() || std::env::args().any(|a| a == ARG)
}

/// Copia programului, dacă `soft-gl` e complet.
fn copy_in(stick: &Path) -> Option<PathBuf> {
    let dir = stick.join(DIR);
    [EXE, "opengl32.dll", "libgallium_wgl.dll"].iter().all(|f| dir.join(f).is_file()).then(|| dir.join(EXE))
}

/// Mapa cu programe, apoi opțiunile primite.
fn child_args(root: &Path, args: impl Iterator<Item = OsString>) -> Vec<OsString> {
    let options = args.filter(|a| a.to_string_lossy().starts_with("--"));
    std::iter::once(root.as_os_str().to_owned()).chain(options).collect()
}

/// Pornește copia din `soft-gl`; `false` dacă lipsește sau nu poate fi pornită.
pub fn relaunch(stick: &Path, root: &Path) -> bool {
    let Some(exe) = copy_in(stick) else { return false };
    Command::new(&exe)
        .args(child_args(root, std::env::args_os().skip(1)))
        .env(ENV, "1")
        .env(DRIVER_ENV, "llvmpipe")
        .env("GLUTIN_WGL_OPENGL_DLL", exe.with_file_name("opengl32.dll"))
        .spawn()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_needs_exe_and_both_dlls() {
        let stick = tempfile::tempdir().unwrap();
        let dir = stick.path().join(DIR);
        std::fs::create_dir(&dir).unwrap();
        for f in ["opengl32.dll", "libgallium_wgl.dll"] {
            std::fs::write(dir.join(f), b"").unwrap();
        }
        assert_eq!(copy_in(stick.path()), None, "fără copia programului Mesa nu merge");
        std::fs::write(dir.join(EXE), b"").unwrap();
        assert_eq!(copy_in(stick.path()), Some(dir.join(EXE)));
    }

    #[test]
    fn stick_dir_of_copy_is_parent() {
        let stick = tempfile::tempdir().unwrap();
        let dir = stick.path().join(DIR);
        std::fs::create_dir(&dir).unwrap();
        assert_eq!(stick_dir(&dir), dir, "o mapă fără Mesa nu e copia");
        std::fs::write(dir.join("opengl32.dll"), b"").unwrap();
        assert_eq!(stick_dir(&dir), stick.path());
        assert_eq!(stick_dir(stick.path()), stick.path());
    }

    #[test]
    fn child_gets_root_and_options() {
        let args = ["alta", "--software-gl"].map(OsString::from);
        assert_eq!(child_args(Path::new(r"E:\Windows"), args.into_iter()), [r"E:\Windows", "--software-gl"]);
    }
}
