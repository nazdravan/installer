//! Erorile de la pornire. Programul nu are consolă: fără o fereastră cu mesaj, o eroare internă
//! (panic) l-ar închide fără ca utilizatorul să vadă ceva.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::software_gl;

/// Cât timp se pregătește OpenGL-ul, o eroare internă înseamnă de obicei un driver video defect.
static PREPARING_GL: AtomicBool = AtomicBool::new(false);

pub fn preparing_gl(on: bool) {
    PREPARING_GL.store(on, Ordering::SeqCst);
}

/// Fereastra stă pe un fir separat: pe firul principal ar livra mesaje ferestrei al cărei cod
/// tocmai a eșuat.
pub fn show_error(text: String) {
    let _ = std::thread::spawn(move || {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Instalator")
            .set_description(text)
            .show()
    })
    .join();
}

/// `fallback`: mapa stick-ului și mapa cu programe, pentru repornirea cu OpenGL software;
/// `None` dacă programul îl folosește deja.
pub fn install_panic_hook(fallback: Option<(PathBuf, PathBuf)>) {
    let main = std::thread::current().id();
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default(info);
        let on_main = std::thread::current().id() == main;
        if on_main
            && PREPARING_GL.load(Ordering::SeqCst)
            && fallback.as_ref().is_some_and(|(stick, root)| software_gl::relaunch(stick, root))
        {
            std::process::exit(0);
        }
        show_error(format!("Eroare internă, instalatorul nu poate continua.\n\n{info}"));
        if on_main {
            std::process::exit(1);
        }
    }));
}
