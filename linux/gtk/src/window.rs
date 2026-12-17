use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk::{gio, glib};
use musiclinks_core::credentials::{self, SpotifyCredentials};
use musiclinks_core::{Resolution, Service, ServiceLink, settings};

use crate::RUNTIME;
use crate::marquee::Marquee;

const COPIED_FEEDBACK: Duration = Duration::from_secs(3);

#[derive(Clone)]
pub struct MainWindow(Rc<Inner>);

struct Inner {
    window: adw::ApplicationWindow,
    stack: gtk::Stack,
    back: gtk::Button,
    gear: gtk::Button,
    entry: gtk::Entry,
    loading: gtk::Box,
    error: gtk::Label,
    result: gtk::Box,
    title: gtk::Label,
    subtitle: gtk::Label,
    list: gtk::ListBox,
    country: gtk::Entry,
    client_id: gtk::Entry,
    client_secret: gtk::PasswordEntry,
    settings_status: gtk::Label,
    state: RefCell<State>,
}

#[derive(Default)]
struct State {
    search: musiclinks_core::SearchInput,
    resolution: Option<Resolution>,
    rows: Vec<Row>,
    copied: Option<Service>,
    // Incrementa a cada cópia para que só o último timer apague o "✓".
    copy_generation: u64,
}

struct Row {
    service: Service,
    marquee: Option<Marquee>,
    copy: Option<gtk::Button>,
    next: Option<gtk::Button>,
}

impl MainWindow {
    pub fn new(app: &adw::Application) -> Self {
        let back = gtk::Button::from_icon_name("go-previous-symbolic");
        back.set_tooltip_text(Some("Voltar"));
        back.set_visible(false);
        let gear = gtk::Button::from_icon_name("emblem-system-symbolic");
        gear.set_tooltip_text(Some("Configurações"));
        let header = adw::HeaderBar::new();
        header.pack_start(&back);
        header.pack_end(&gear);

        let entry = gtk::Entry::builder()
            .placeholder_text("Cole um link de música ou álbum")
            .hexpand(true)
            .build();
        let paste = gtk::Button::with_label("Colar");
        paste.set_tooltip_text(Some("Colar da área de transferência e converter"));
        let input_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        input_row.append(&entry);
        input_row.append(&paste);

        let loading = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let spinner = gtk::Spinner::new();
        spinner.start();
        loading.append(&spinner);
        loading.append(&dim_label("Procurando nos outros serviços…"));
        loading.set_visible(false);

        let error = gtk::Label::new(None);
        error.set_wrap(true);
        error.set_xalign(0.0);
        error.add_css_class("error");
        error.set_visible(false);

        let title = gtk::Label::new(None);
        title.set_xalign(0.0);
        title.set_wrap(true);
        title.add_css_class("title-4");
        let subtitle = dim_label("");
        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::None);
        list.add_css_class("boxed-list");
        let copy_all = gtk::Button::with_label("Copiar todos os links");
        copy_all.set_halign(gtk::Align::Start);
        let result = gtk::Box::new(gtk::Orientation::Vertical, 8);
        result.append(&title);
        result.append(&subtitle);
        result.append(&list);
        result.append(&copy_all);
        result.set_visible(false);

        let quit = gtk::Button::with_label("Sair");
        quit.set_halign(gtk::Align::End);
        quit.set_vexpand(true);
        quit.set_valign(gtk::Align::End);

        let converter = gtk::Box::new(gtk::Orientation::Vertical, 12);
        set_margins(&converter, 14);
        for child in [input_row.upcast_ref::<gtk::Widget>(), loading.upcast_ref(), error.upcast_ref(), result.upcast_ref(), quit.upcast_ref()] {
            converter.append(child);
        }

        let country = gtk::Entry::builder().placeholder_text("BR").max_length(2).width_chars(4).halign(gtk::Align::Start).build();
        let client_id = gtk::Entry::builder().placeholder_text("Client ID").build();
        let client_secret = gtk::PasswordEntry::builder().placeholder_text("Client Secret").show_peek_icon(true).build();
        let save = gtk::Button::with_label("Salvar");
        save.add_css_class("suggested-action");
        let settings_status = dim_label("");
        let save_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        save_row.append(&save);
        save_row.append(&settings_status);

        let settings_page = gtk::Box::new(gtk::Orientation::Vertical, 10);
        set_margins(&settings_page, 14);
        settings_page.append(&heading("País da loja"));
        settings_page.append(&description(&format!(
            "Código de duas letras da loja do Apple Music, Spotify e Qobuz (ex.: BR, US). Use o mesmo país da sua conta: \
             o catálogo muda de um país para outro. Em branco, usa o idioma do sistema ({}).",
            musiclinks_core::locale_country()
        )));
        settings_page.append(&country);
        settings_page.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        settings_page.append(&heading("Spotify"));
        settings_page.append(&description(
            "Para achar o link direto no Spotify, crie um app em developer.spotify.com/dashboard com a Web API \
             habilitada e cole o Client ID e o Client Secret. Sem isso, o Spotify aparece como link de busca.",
        ));
        settings_page.append(&client_id);
        settings_page.append(&client_secret);
        settings_page.append(&save_row);

        let stack = gtk::Stack::new();
        stack.set_transition_type(gtk::StackTransitionType::SlideLeftRight);
        stack.add_named(&converter, Some("converter"));
        stack.add_named(&settings_page, Some("settings"));

        let toolbar = adw::ToolbarView::new();
        toolbar.add_top_bar(&header);
        toolbar.set_content(Some(&stack));

        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title("Music Links")
            .default_width(540)
            .content(&toolbar)
            .build();
        // Fechar só esconde: o app continua na bandeja e reabre rápido pelo atalho.
        window.connect_close_request(|window| {
            window.set_visible(false);
            glib::Propagation::Stop
        });

        let this = MainWindow(Rc::new(Inner {
            window,
            stack,
            back,
            gear,
            entry,
            loading,
            error,
            result,
            title,
            subtitle,
            list,
            country,
            client_id,
            client_secret,
            settings_status,
            state: RefCell::new(State::default()),
        }));

        this.0.entry.connect_changed(glib::clone!(#[strong] this, move |entry| this.edit(entry.text().as_str())));
        this.0.entry.connect_activate(glib::clone!(#[strong] this, move |_| this.convert()));
        paste.connect_clicked(glib::clone!(#[strong] this, move |_| this.paste()));
        copy_all.connect_clicked(glib::clone!(#[strong] this, move |_| this.copy_all()));
        quit.connect_clicked(glib::clone!(#[strong] app, move |_| app.quit()));
        this.0.gear.connect_clicked(glib::clone!(#[strong] this, move |_| this.open_settings()));
        this.0.back.connect_clicked(glib::clone!(#[strong] this, move |_| this.close_settings()));
        save.connect_clicked(glib::clone!(#[strong] this, move |_| this.save_settings()));
        this
    }

    pub fn present_and_paste(&self) {
        self.0.window.present();
        self.paste();
    }

    fn paste(&self) {
        let this = self.clone();
        let clipboard = self.0.window.clipboard();
        glib::spawn_future_local(async move {
            let Ok(Some(text)) = clipboard.read_text_future().await else { return };
            let link = text.trim().to_string();
            let state = this.0.state.borrow();
            let is_new = link != this.0.entry.text().as_str() || (state.resolution.is_none() && !this.0.loading.is_visible());
            drop(state);
            if musiclinks_core::parse(&link).is_some() && is_new {
                this.0.entry.set_text(&link);
                this.convert();
            }
        });
    }

    fn edit(&self, text: &str) {
        let timer = {
            let mut state = self.0.state.borrow_mut();
            state.resolution = None;
            state.search.edit(text)
        };
        self.0.loading.set_visible(false);
        self.0.error.set_visible(false);
        self.0.result.set_visible(false);
        let Some(timer) = timer else { return };
        let this = self.clone();
        glib::timeout_add_local_once(musiclinks_core::AUTO_SEARCH_DELAY, move || {
            if this.0.state.borrow().search.is_current(timer) {
                this.convert();
            }
        });
    }

    fn convert(&self) {
        if self.0.loading.is_visible() {
            return;
        }
        let request = {
            let mut state = self.0.state.borrow_mut();
            state.resolution = None;
            state.copied = None;
            state.search.start()
        };
        self.0.loading.set_visible(true);
        self.0.error.set_visible(false);
        self.0.result.set_visible(false);

        let text = self.0.entry.text().to_string();
        let this = self.clone();
        glib::spawn_future_local(async move {
            let job = RUNTIME.spawn(async move {
                musiclinks_core::resolve(&text, &musiclinks_core::default_country()).await.map_err(|e| e.to_string())
            });
            let result = job.await.unwrap_or_else(|_| Err("Falha inesperada na conversão.".into()));
            if !this.0.state.borrow().search.is_current(request) {
                return;
            }
            this.0.loading.set_visible(false);
            match result {
                Ok(resolution) => this.show(resolution),
                Err(error) => {
                    this.0.error.set_text(&error);
                    this.0.error.set_visible(true);
                }
            }
        });
    }

    fn show(&self, resolution: Resolution) {
        let info = &resolution.info;
        self.0.title.set_text(&info.title);
        self.0.subtitle.set_text(&format!("{} · {}", info.artist, info.kind.display_name()));

        while let Some(child) = self.0.list.first_child() {
            self.0.list.remove(&child);
        }
        let rows: Vec<Row> = resolution.links.iter().map(|link| self.add_row(link)).collect();

        let mut state = self.0.state.borrow_mut();
        state.rows = rows;
        state.resolution = Some(resolution);
        drop(state);
        self.0.result.set_visible(true);
    }

    fn add_row(&self, link: &ServiceLink) -> Row {
        let service = link.service;
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        set_margins(&row, 8);
        let name = gtk::Label::new(Some(service.display_name()));
        name.set_xalign(0.0);
        name.set_width_chars(13);
        row.append(&name);

        let mut entry = Row { service, marquee: None, copy: None, next: None };
        if link.is_search_fallback {
            let missing = dim_label("não encontrado, abrir busca");
            missing.add_css_class("italic");
            missing.set_hexpand(true);
            row.append(&missing);
        } else {
            let marquee = Marquee::new(&link.option().label());
            marquee.widget().set_tooltip_text(Some(link.url()));
            row.append(marquee.widget());

            let copy = flat_button("edit-copy-symbolic", "Copiar link");
            copy.connect_clicked(glib::clone!(#[strong(rename_to = this)] self, move |_| this.copy(service)));
            row.append(&copy);

            let next = flat_button("view-refresh-symbolic", "");
            next.connect_clicked(glib::clone!(#[strong(rename_to = this)] self, move |_| this.next_alternative(service)));
            row.append(&next);
            update_next_button(&next, link);

            entry = Row { service, marquee: Some(marquee), copy: Some(copy), next: Some(next) };
        }

        let open_icon = if link.is_search_fallback { "system-search-symbolic" } else { "adw-external-link-symbolic" };
        let open_tip = if link.is_search_fallback { format!("Buscar no {}", service.display_name()) } else { "Abrir".into() };
        let open = flat_button(open_icon, &open_tip);
        open.connect_clicked(glib::clone!(#[strong(rename_to = this)] self, move |_| this.open(service)));
        row.append(&open);

        self.0.list.append(&row);
        entry
    }

    fn link(&self, service: Service) -> Option<ServiceLink> {
        self.0.state.borrow().resolution.as_ref()?.links.iter().find(|l| l.service == service).cloned()
    }

    fn copy(&self, service: Service) {
        let Some(link) = self.link(service) else { return };
        self.0.window.clipboard().set_text(link.url());

        let generation = {
            let mut state = self.0.state.borrow_mut();
            state.copied = Some(service);
            state.copy_generation += 1;
            state.copy_generation
        };
        self.refresh_copy_icons();
        let this = self.clone();
        glib::timeout_add_local_once(COPIED_FEEDBACK, move || {
            let mut state = this.0.state.borrow_mut();
            if state.copy_generation == generation {
                state.copied = None;
                drop(state);
                this.refresh_copy_icons();
            }
        });
    }

    fn refresh_copy_icons(&self) {
        let state = self.0.state.borrow();
        for row in &state.rows {
            if let Some(copy) = &row.copy {
                let icon = if state.copied == Some(row.service) { "object-select-symbolic" } else { "edit-copy-symbolic" };
                copy.set_icon_name(icon);
            }
        }
    }

    fn next_alternative(&self, service: Service) {
        let mut state = self.0.state.borrow_mut();
        let Some(link) = state.resolution.as_mut().and_then(|r| r.links.iter_mut().find(|l| l.service == service)) else { return };
        link.next_alternative();
        let link = link.clone();
        if state.copied == Some(service) {
            state.copied = None;
        }
        if let Some(row) = state.rows.iter().find(|r| r.service == service) {
            if let Some(marquee) = &row.marquee {
                marquee.set_text(&link.option().label());
                marquee.widget().set_tooltip_text(Some(link.url()));
            }
            if let Some(next) = &row.next {
                update_next_button(next, &link);
            }
        }
        drop(state);
        self.refresh_copy_icons();
    }

    fn copy_all(&self) {
        let state = self.0.state.borrow();
        let Some(resolution) = &state.resolution else { return };
        let lines: Vec<String> = resolution
            .links
            .iter()
            .filter(|l| !l.is_search_fallback)
            .map(|l| format!("{}: {}", l.service.display_name(), l.url()))
            .collect();
        self.0.window.clipboard().set_text(&lines.join("\n"));
    }

    fn open(&self, service: Service) {
        let Some(link) = self.link(service) else { return };
        gtk::UriLauncher::new(link.url()).launch(Some(&self.0.window), gio::Cancellable::NONE, |_| {});
    }

    fn open_settings(&self) {
        self.0.stack.set_visible_child_name("settings");
        self.0.back.set_visible(true);
        self.0.gear.set_visible(false);
        self.0.settings_status.set_text("");

        let this = self.clone();
        glib::spawn_future_local(async move {
            // O chaveiro (Secret Service) tem API bloqueante e precisa do contexto do tokio.
            let loaded = RUNTIME
                .spawn_blocking(|| (settings::store_country().unwrap_or_default(), credentials::load()))
                .await;
            if let Ok((country, credentials)) = loaded {
                this.0.country.set_text(&country);
                this.0.client_id.set_text(&credentials.client_id);
                this.0.client_secret.set_text(&credentials.client_secret);
            }
        });
    }

    fn close_settings(&self) {
        self.0.stack.set_visible_child_name("converter");
        self.0.back.set_visible(false);
        self.0.gear.set_visible(true);
    }

    fn save_settings(&self) {
        let country = self.0.country.text().to_string();
        let credentials = SpotifyCredentials {
            client_id: self.0.client_id.text().to_string(),
            client_secret: self.0.client_secret.text().to_string(),
        };
        let this = self.clone();
        glib::spawn_future_local(async move {
            let saved = RUNTIME
                .spawn_blocking(move || {
                    settings::set_store_country(&country)?;
                    credentials::save(&credentials)
                })
                .await
                .unwrap_or_else(|_| Err("falha ao acessar o chaveiro".into()));
            this.0.settings_status.set_text(&match saved {
                Ok(()) => "Configurações salvas".to_string(),
                Err(error) => format!("Erro ao salvar: {error}"),
            });
        });
    }
}

fn update_next_button(button: &gtk::Button, link: &ServiceLink) {
    button.set_sensitive(link.has_alternatives());
    let tip = if link.has_alternatives() {
        format!("Outra versão ({} de {})", link.index + 1, link.options.len())
    } else {
        "Sem outras versões encontradas".to_string()
    };
    button.set_tooltip_text(Some(&tip));
}

fn flat_button(icon: &str, tooltip: &str) -> gtk::Button {
    let button = gtk::Button::from_icon_name(icon);
    button.add_css_class("flat");
    button.set_valign(gtk::Align::Center);
    if !tooltip.is_empty() {
        button.set_tooltip_text(Some(tooltip));
    }
    button
}

fn dim_label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.add_css_class("dim-label");
    label
}

fn heading(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.add_css_class("heading");
    label
}

fn description(text: &str) -> gtk::Label {
    let label = dim_label(text);
    label.set_wrap(true);
    label.add_css_class("caption");
    label
}

fn set_margins(widget: &impl IsA<gtk::Widget>, margin: i32) {
    widget.set_margin_top(margin);
    widget.set_margin_bottom(margin);
    widget.set_margin_start(margin);
    widget.set_margin_end(margin);
}
