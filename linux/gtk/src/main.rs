mod marquee;
mod tray;
mod window;

use std::cell::OnceCell;
use std::sync::LazyLock;

use adw::prelude::*;
use gtk::glib;

use crate::tray::TrayEvent;
use crate::window::MainWindow;

pub const APP_ID: &str = "io.musiclinks.MusicLinks";

/// O core (reqwest, chaveiro) e a bandeja rodam no tokio; a interface roda no loop do GTK.
pub static RUNTIME: LazyLock<tokio::runtime::Runtime> = LazyLock::new(|| {
    tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("runtime do tokio")
});

thread_local! {
    static WINDOW: OnceCell<MainWindow> = const { OnceCell::new() };
}

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();

    app.connect_startup(|app| {
        // Continua rodando com a janela fechada: a bandeja e o atalho reabrem na hora.
        std::mem::forget(app.hold());
        let events = tray::spawn();
        let app = app.clone();
        glib::spawn_future_local(async move {
            while let Ok(event) = events.recv().await {
                match event {
                    TrayEvent::Open => app.activate(),
                    TrayEvent::Quit => app.quit(),
                }
            }
        });
    });

    // Abrir o app de novo (atalho, menu, bandeja) só ativa a instância que já está rodando.
    app.connect_activate(|app| {
        WINDOW.with(|cell| cell.get_or_init(|| MainWindow::new(app)).present_and_paste());
    });

    app.run()
}
