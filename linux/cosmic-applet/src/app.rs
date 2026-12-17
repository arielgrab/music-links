use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::{Alignment, Length, Limits, window::Id};
use cosmic::prelude::*;
use cosmic::widget::{self, icon};
use std::time::Duration;

use crate::marquee::marquee;
use musiclinks_core::credentials::{self, SpotifyCredentials};
use musiclinks_core::{settings, Resolution, Service};

const PANEL_ICON: &str = "io.musiclinks.Applet-symbolic";
const COPIED_FEEDBACK: Duration = Duration::from_secs(3);

#[derive(Default, PartialEq)]
enum Screen {
    #[default]
    Converter,
    Settings,
}

#[derive(Default)]
pub struct AppModel {
    core: cosmic::Core,
    popup: Option<Id>,
    screen: Screen,
    input: String,
    search: musiclinks_core::SearchInput,
    loading: bool,
    resolution: Option<Resolution>,
    error: Option<String>,
    copied: Option<Service>,
    // Incrementa a cada cópia para que só o último timer apague o "✓".
    copy_generation: u64,
    country: String,
    client_id: String,
    client_secret: String,
    secret_hidden: bool,
    settings_status: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    InputChanged(String),
    AutoSearch(u64),
    Convert,
    Paste,
    Pasted(Option<String>),
    Resolved(u64, Result<Resolution, String>),
    Copy(Service, String),
    CopiedExpired(u64),
    NextAlternative(Service),
    CopyAll,
    Open(String),
    OpenSettings,
    CloseSettings,
    SettingsLoaded((String, SpotifyCredentials)),
    CountryChanged(String),
    ClientIdChanged(String),
    ClientSecretChanged(String),
    ToggleSecret,
    SaveSettings,
    SettingsSaved(Result<(), String>),
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.musiclinks.Applet";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(core: cosmic::Core, _flags: Self::Flags) -> (Self, Task<cosmic::Action<Self::Message>>) {
        (AppModel { core, secret_hidden: true, ..Default::default() }, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Self::Message> {
        self.core.applet.icon_button(PANEL_ICON).on_press(Message::TogglePopup).into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        let content = match self.screen {
            Screen::Converter => self.converter_view(),
            Screen::Settings => self.settings_view(),
        };
        self.core.applet.popup_container(widget::container(content).padding(12)).into()
    }

    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        match message {
            Message::TogglePopup => {
                if let Some(popup) = self.popup.take() {
                    return destroy_popup(popup);
                }
                let id = Id::unique();
                self.popup = Some(id);
                let mut settings =
                    self.core.applet.get_popup_settings(self.core.main_window_id().unwrap(), id, None, None, None);
                settings.positioner.size_limits =
                    Limits::NONE.min_width(380.0).max_width(460.0).min_height(120.0).max_height(800.0);
                return Task::batch([get_popup(settings), read_clipboard()]);
            }
            Message::PopupClosed(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                    self.screen = Screen::Converter;
                }
            }
            Message::InputChanged(text) => {
                if text != self.input {
                    self.input = text;
                    self.loading = false;
                    self.resolution = None;
                    self.error = None;
                    if let Some(timer) = self.search.edit(&self.input) {
                        return cosmic::task::future(async move {
                            tokio::time::sleep(musiclinks_core::AUTO_SEARCH_DELAY).await;
                            Message::AutoSearch(timer)
                        });
                    }
                }
            }
            Message::AutoSearch(timer) => {
                if self.search.is_current(timer) {
                    return self.convert();
                }
            }
            Message::Convert => {
                if !self.loading {
                    return self.convert();
                }
            }
            Message::Paste => return read_clipboard(),
            Message::Pasted(Some(text)) => {
                let link = text.trim().to_string();
                let is_new = link != self.input || (self.resolution.is_none() && !self.loading);
                if musiclinks_core::parse(&link).is_some() && is_new {
                    self.input = link;
                    return self.convert();
                }
            }
            Message::Pasted(None) => {}
            Message::Resolved(request, result) => {
                if self.search.is_current(request) {
                    self.loading = false;
                    match result {
                        Ok(resolution) => self.resolution = Some(resolution),
                        Err(error) => self.error = Some(error),
                    }
                }
            }
            Message::Copy(service, url) => {
                self.copied = Some(service);
                self.copy_generation += 1;
                let generation = self.copy_generation;
                let expire = cosmic::task::future(async move {
                    tokio::time::sleep(COPIED_FEEDBACK).await;
                    Message::CopiedExpired(generation)
                });
                return Task::batch([cosmic::iced::clipboard::write(url), expire]);
            }
            Message::CopiedExpired(generation) => {
                if generation == self.copy_generation {
                    self.copied = None;
                }
            }
            Message::NextAlternative(service) => {
                if let Some(link) = self.resolution.as_mut().and_then(|r| r.links.iter_mut().find(|l| l.service == service)) {
                    link.next_alternative();
                }
                if self.copied == Some(service) {
                    self.copied = None;
                }
            }
            Message::CopyAll => {
                if let Some(resolution) = &self.resolution {
                    let lines: Vec<String> = resolution
                        .links
                        .iter()
                        .filter(|l| !l.is_search_fallback)
                        .map(|l| format!("{}: {}", l.service.display_name(), l.url()))
                        .collect();
                    return cosmic::iced::clipboard::write(lines.join("\n"));
                }
            }
            Message::Open(url) => {
                let _ = std::process::Command::new("xdg-open").arg(url).spawn();
            }
            Message::OpenSettings => {
                self.screen = Screen::Settings;
                self.settings_status = None;
                return blocking(
                    || (settings::store_country().unwrap_or_default(), credentials::load()),
                    Message::SettingsLoaded,
                );
            }
            Message::CloseSettings => self.screen = Screen::Converter,
            Message::SettingsLoaded((country, credentials)) => {
                self.country = country;
                self.client_id = credentials.client_id;
                self.client_secret = credentials.client_secret;
            }
            Message::CountryChanged(value) => {
                self.country = value.chars().filter(char::is_ascii_alphabetic).take(2).collect::<String>().to_uppercase();
                self.settings_status = None;
            }
            Message::ClientIdChanged(value) => {
                self.client_id = value;
                self.settings_status = None;
            }
            Message::ClientSecretChanged(value) => {
                self.client_secret = value;
                self.settings_status = None;
            }
            Message::ToggleSecret => self.secret_hidden = !self.secret_hidden,
            Message::SaveSettings => {
                let country = self.country.clone();
                let credentials =
                    SpotifyCredentials { client_id: self.client_id.clone(), client_secret: self.client_secret.clone() };
                return blocking(
                    move || {
                        settings::set_store_country(&country)?;
                        credentials::save(&credentials)
                    },
                    Message::SettingsSaved,
                );
            }
            Message::SettingsSaved(result) => {
                self.settings_status = Some(match result {
                    Ok(()) => "Configurações salvas".to_string(),
                    Err(error) => format!("Erro ao salvar: {error}"),
                });
            }
        }
        Task::none()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

impl AppModel {
    fn convert(&mut self) -> Task<cosmic::Action<Message>> {
        self.loading = true;
        self.error = None;
        self.resolution = None;
        self.copied = None;
        let request = self.search.start();
        let text = self.input.clone();
        cosmic::task::future(async move {
            let country = musiclinks_core::default_country();
            let result = musiclinks_core::resolve(&text, &country).await.map_err(|e| e.to_string());
            Message::Resolved(request, result)
        })
    }

    fn converter_view(&self) -> Element<'_, Message> {
        let input = widget::text_input("Cole um link de música ou álbum", &self.input)
            .on_input(Message::InputChanged)
            .on_paste(Message::InputChanged)
            .on_submit(|_| Message::Convert)
            .width(Length::Fill);
        let header = widget::Row::new()
            .push(input)
            .push(widget::button::standard("Colar").on_press(Message::Paste))
            .spacing(8)
            .align_y(Alignment::Center);

        let mut column = widget::Column::new().spacing(12).push(header);

        if self.loading {
            column = column.push(widget::text::body("Procurando nos outros serviços…"));
        }
        if let Some(error) = &self.error {
            column = column.push(widget::text::body(error.clone()));
        }
        if let Some(resolution) = &self.resolution {
            column = column.push(self.resolution_view(resolution));
        }

        let footer = widget::Row::new()
            .push(
                widget::button::icon(icon::from_name("emblem-system-symbolic"))
                    .on_press(Message::OpenSettings)
                    .tooltip("Configurações"),
            )
            .align_y(Alignment::Center);

        column.push(widget::divider::horizontal::default()).push(footer).into()
    }

    fn resolution_view<'a>(&'a self, resolution: &'a Resolution) -> Element<'a, Message> {
        let info = &resolution.info;
        let mut column = widget::Column::new()
            .spacing(6)
            .push(widget::text::heading(info.title.clone()))
            .push(widget::text::caption(format!("{} · {}", info.artist, info.kind.display_name())));

        for link in &resolution.links {
            let mut row = widget::Row::new()
                .spacing(8)
                .align_y(Alignment::Center)
                .push(widget::text::body(link.service.display_name()).width(Length::Fixed(110.0)));

            if link.is_search_fallback {
                row = row.push(widget::text::caption("não encontrado, abrir busca").width(Length::Fill));
            } else {
                let copy_icon = if self.copied == Some(link.service) { "object-select-symbolic" } else { "edit-copy-symbolic" };
                let next = widget::button::icon(icon::from_name("view-refresh-symbolic"))
                    .on_press_maybe(link.has_alternatives().then_some(Message::NextAlternative(link.service)))
                    .tooltip(if link.has_alternatives() {
                        format!("Outra versão ({} de {})", link.index + 1, link.options.len())
                    } else {
                        "Sem outras versões encontradas".to_string()
                    });
                row = row
                    .push(widget::tooltip(
                        marquee(link.option().label()).size(13.0),
                        widget::text::caption(link.url().to_string()),
                        widget::tooltip::Position::Top,
                    ))
                    .push(
                        widget::button::icon(icon::from_name(copy_icon))
                            .on_press(Message::Copy(link.service, link.url().to_string())),
                    )
                    .push(next);
            }
            let open_icon = if link.is_search_fallback { "system-search-symbolic" } else { "external-link-symbolic" };
            row = row.push(
                widget::button::icon(icon::from_name(open_icon)).on_press(Message::Open(link.url().to_string())),
            );
            column = column.push(row);
        }

        column.push(widget::button::standard("Copiar todos os links").on_press(Message::CopyAll)).into()
    }

    fn settings_view(&self) -> Element<'_, Message> {
        let header = widget::Row::new()
            .spacing(8)
            .align_y(Alignment::Center)
            .push(widget::button::icon(icon::from_name("go-previous-symbolic")).on_press(Message::CloseSettings))
            .push(widget::text::heading("Configurações"));

        let mut save_row = widget::Row::new()
            .spacing(8)
            .align_y(Alignment::Center)
            .push(widget::button::suggested("Salvar").on_press(Message::SaveSettings));
        if let Some(status) = &self.settings_status {
            save_row = save_row.push(widget::text::caption(status.clone()));
        }

        widget::Column::new()
            .spacing(10)
            .push(header)
            .push(widget::divider::horizontal::default())
            .push(widget::text::heading("País da loja"))
            .push(widget::text::caption(format!(
                "Código de duas letras da loja do Apple Music, Spotify e Qobuz (ex.: BR, US). Use o mesmo país da sua \
                 conta: o catálogo muda de um país para outro. Em branco, usa o idioma do sistema ({}).",
                musiclinks_core::locale_country()
            )))
            .push(
                widget::text_input("BR", &self.country)
                    .on_input(Message::CountryChanged)
                    .width(Length::Fixed(80.0)),
            )
            .push(widget::divider::horizontal::default())
            .push(widget::text::heading("Spotify"))
            .push(widget::text::caption(
                "Para achar o link direto no Spotify, crie um app em developer.spotify.com/dashboard com a Web API \
                 habilitada e cole o Client ID e o Client Secret. Sem isso, o Spotify aparece como link de busca.",
            ))
            .push(widget::text_input("Client ID", &self.client_id).on_input(Message::ClientIdChanged))
            .push(
                widget::secure_input("Client Secret", &self.client_secret, Some(Message::ToggleSecret), self.secret_hidden)
                    .on_input(Message::ClientSecretChanged),
            )
            .push(save_row)
            .into()
    }
}

fn read_clipboard() -> Task<cosmic::Action<Message>> {
    cosmic::iced::clipboard::read().map(|text| cosmic::Action::App(Message::Pasted(text)))
}

// O chaveiro (Secret Service) tem API bloqueante e precisa do contexto do tokio: roda numa thread de bloqueio.
fn blocking<T, F>(work: F, to_message: fn(T) -> Message) -> Task<cosmic::Action<Message>>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    cosmic::task::future(async move {
        match tokio::task::spawn_blocking(work).await {
            Ok(value) => to_message(value),
            Err(_) => Message::SettingsSaved(Err("falha ao acessar o chaveiro".into())),
        }
    })
}
