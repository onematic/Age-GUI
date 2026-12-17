#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]


mod crypto;
mod i18n;
mod keys;
mod ui;
mod ui_contacts;
mod ui_dialogs;
mod ui_file_ops;
mod ui_find_signer;
mod ui_form_doc_process;
mod ui_form_identity;
mod ui_form_menu;
mod ui_form_recipients;
mod ui_form_status;
mod ui_helpers;
mod ui_identity;

use ui::AgeGui;

fn main() -> eframe::Result<()> {
//    #[cfg(target_os = "linux")]
//    {/* Debe ejecutarse antes de inicializar eframe / winit
//      * solamente así permitirá el arrastar y soltar ficheros
//      * (a menos que se esté empleando X11)*/
//        unsafe {
//            std::env::remove_var("WAYLAND_DISPLAY");
//        }
//    }
    /*Esto era un parche para que funcione arrastrar y soltar
     * lo ideal es quitarlo y advertir que, en la versión actual
     * de winit no puedo solucionarlo*/
    // En Windows, utilizar DirectX 12 en lugar de Vulkan.

    #[cfg(target_os = "windows")]
    {/* Debe ejecutarse antes de inicializar eframe / winit
      * porque WGPU con Vulkan entra en pánico y no arranca la aplicación
      * Quizás sea el controlador Intel igvk64.dll el módulo responsable.
      * En cualquier caso con esta solución deja de funcionar arrastrar y soltar ficheros
      */
        if std::env::var_os("WGPU_BACKEND").is_none() {
            unsafe {
                std::env::set_var("WGPU_BACKEND", "dx12");
            }
        }
    }

    let icon = load_icon();

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([720.0, 885.0])
        .with_min_inner_size([400.0, 600.0])
        .with_resizable(true)
        .with_app_id("age-gui"); // <- Crucial para Linux (asocia la app con su lanzador)

    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        persist_window: true,
        ..Default::default()
    };

    eframe::run_native(
        "Age GUI",
        options,
        Box::new(|_| Ok(Box::new(AgeGui::default()))),
    )
}

fn asset_path(relative: &str) -> Option<std::path::PathBuf> {
    // camino del directorio de trabajo cwd
    // 1. Relativo al CWD (comportamiento actual, útil en desarrollo)
    let cwd = std::path::PathBuf::from(relative);
    if cwd.exists() {
        return Some(cwd);
    }

    // 2. Relativo al directorio del ejecutable
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidates = [
                dir.join(relative),
                dir.join("..").join(relative),          // .app/Contents/MacOS/../..
                dir.join("../Resources").join(relative), // macOS bundle
                dir.join("../../assets").join(relative),
                // Instalación de sistema (deb /usr/bin + /usr/share)
                std::path::PathBuf::from("/usr/share/age-gui").join(relative),
                std::path::PathBuf::from("/usr/local/share/age-gui").join(relative),
                //std::path::PathBuf::from("/usr/share/age-gui/assets").join(relative),
            ];
            for c in candidates {
                if c.exists() {
                    return Some(c);
                }
            }
        }
    }
    None
}
fn load_icon() -> Option<egui::IconData> {
    let path = asset_path("assets/icon-256.png")?;
    let img = image::open(&path).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}

