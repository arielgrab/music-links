//! Ícone na bandeja (StatusNotifierItem): KDE, COSMIC, Waybar/Hyprland, XFCE e GNOME com a extensão AppIndicator.

use ksni::menu::StandardItem;
use ksni::{MenuItem, TrayMethods};

use crate::RUNTIME;

pub enum TrayEvent {
    Open,
    Quit,
}

struct MusicTray {
    events: async_channel::Sender<TrayEvent>,
}

impl ksni::Tray for MusicTray {
    fn id(&self) -> String {
        "music-links".into()
    }

    fn title(&self) -> String {
        "Music Links".into()
    }

    fn icon_name(&self) -> String {
        "io.musiclinks.MusicLinks-symbolic".into()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.events.try_send(TrayEvent::Open);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: "Abrir Music Links".into(),
                activate: Box::new(|tray: &mut Self| {
                    let _ = tray.events.try_send(TrayEvent::Open);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Sair".into(),
                activate: Box::new(|tray: &mut Self| {
                    let _ = tray.events.try_send(TrayEvent::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

/// Sem bandeja disponível (ex.: GNOME sem a extensão), o app segue só com a janela e o atalho.
pub fn spawn() -> async_channel::Receiver<TrayEvent> {
    let (events, receiver) = async_channel::unbounded();
    RUNTIME.spawn(async move {
        if let Ok(handle) = (MusicTray { events }).spawn().await {
            std::future::pending::<()>().await;
            drop(handle);
        }
    });
    receiver
}
