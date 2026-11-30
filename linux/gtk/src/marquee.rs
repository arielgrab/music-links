//! Texto de uma linha que, quando não cabe, rola em loop: espera no início, dá uma volta completa
//! (o texto reaparece depois de um espaço) e para de novo na posição original.

use gtk::glib;
use gtk::prelude::*;

const PAUSE_SECS: f64 = 2.0;
/// Pixels por segundo.
const SPEED: f64 = 30.0;
/// Espaço entre o fim do texto e o começo da próxima cópia.
const GAP: i32 = 40;

#[derive(Clone)]
pub struct Marquee {
    root: gtk::ScrolledWindow,
    first: gtk::Label,
    second: gtk::Label,
}

impl Marquee {
    pub fn new(text: &str) -> Self {
        let first = label(text);
        let second = label(text);
        second.set_visible(false);

        let content = gtk::Box::new(gtk::Orientation::Horizontal, GAP);
        content.append(&first);
        content.append(&second);

        // Rolagem sem barra visível: o deslocamento é controlado pelo tick abaixo.
        let root = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::External)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .hexpand(true)
            .child(&content)
            .build();

        let marquee = Marquee { root, first, second };
        marquee.animate();
        marquee
    }

    pub fn widget(&self) -> &gtk::ScrolledWindow {
        &self.root
    }

    pub fn set_text(&self, text: &str) {
        self.first.set_text(text);
        self.second.set_text(text);
    }

    fn animate(&self) {
        let first = self.first.clone();
        let second = self.second.clone();
        let started = std::cell::Cell::new(None::<i64>);
        let last_text = std::cell::RefCell::new(String::new());

        self.root.add_tick_callback(move |root, clock| {
            let text_width = first.measure(gtk::Orientation::Horizontal, -1).1;
            let overflows = text_width > root.width();
            second.set_visible(overflows);

            if first.text().as_str() != last_text.borrow().as_str() {
                last_text.replace(first.text().to_string());
                started.set(None);
            }
            if !overflows {
                started.set(None);
                root.hadjustment().set_value(0.0);
                return glib::ControlFlow::Continue;
            }

            let now = clock.frame_time();
            let start = *started.get().get_or_insert(now);
            started.set(Some(start));

            // Ao andar texto + espaço, a segunda cópia ocupa exatamente o lugar da primeira,
            // então o recomeço do ciclo não aparece na tela.
            let distance = f64::from(text_width + GAP);
            let cycle = PAUSE_SECS + distance / SPEED;
            let elapsed = (now - start) as f64 / 1_000_000.0;
            let in_cycle = elapsed % cycle;
            let offset = if in_cycle < PAUSE_SECS { 0.0 } else { (in_cycle - PAUSE_SECS) * SPEED };
            root.hadjustment().set_value(offset);
            glib::ControlFlow::Continue
        });
    }
}

fn label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_single_line_mode(true);
    label.add_css_class("dim-label");
    label
}
