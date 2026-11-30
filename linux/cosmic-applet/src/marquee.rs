//! Texto de uma linha que, quando não cabe, rola em loop: espera no início, dá uma volta completa
//! (o texto reaparece depois de um espaço) e para de novo na posição original.

use std::time::{Duration, Instant};

use cosmic::iced::advanced::layout::{self, Layout};
use cosmic::iced::advanced::renderer::{self, Renderer as _};
use cosmic::iced::advanced::text::{self, Paragraph as _, Renderer as _};
use cosmic::iced::advanced::widget::{Tree, Widget, tree};
use cosmic::iced::advanced::{Clipboard, Shell};
use cosmic::iced::{Event, Length, Pixels, Point, Rectangle, Size, alignment, mouse, window};

const PAUSE: Duration = Duration::from_secs(2);
/// Pixels por segundo.
const SPEED: f32 = 30.0;
/// Espaço entre o fim do texto e o começo da próxima cópia.
const GAP: f32 = 40.0;

type Paragraph = <cosmic::Renderer as text::Renderer>::Paragraph;

pub struct Marquee {
    text: String,
    size: Option<f32>,
}

pub fn marquee(text: impl Into<String>) -> Marquee {
    Marquee { text: text.into(), size: None }
}

impl Marquee {
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }
}

#[derive(Default)]
struct State {
    content: String,
    paragraph: Option<Paragraph>,
    started: Option<Instant>,
    now: Option<Instant>,
}

impl State {
    fn text_width(&self) -> f32 {
        self.paragraph.as_ref().map_or(0.0, |p| p.min_bounds().width)
    }

    /// Deslocamento atual e, durante a pausa, o instante em que a rolagem recomeça.
    fn offset(&self) -> (f32, Option<Instant>) {
        let (Some(started), Some(now)) = (self.started, self.now) else { return (0.0, None) };
        let distance = self.text_width() + GAP;
        let cycle = PAUSE + Duration::from_secs_f32(distance / SPEED);
        let elapsed = now.duration_since(started);
        let in_cycle = Duration::from_secs_f64(elapsed.as_secs_f64() % cycle.as_secs_f64());
        if in_cycle < PAUSE {
            return (0.0, Some(now + (PAUSE - in_cycle)));
        }
        ((in_cycle - PAUSE).as_secs_f32() * SPEED, None)
    }
}

impl<Message> Widget<Message, cosmic::Theme, cosmic::Renderer> for Marquee {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &cosmic::Renderer, limits: &layout::Limits) -> layout::Node {
        let state = tree.state.downcast_mut::<State>();
        if state.paragraph.is_none() || state.content != self.text {
            state.paragraph = Some(Paragraph::with_text(text::Text {
                content: self.text.as_str(),
                bounds: Size::INFINITE,
                size: self.size.map_or_else(|| renderer.default_size(), Pixels),
                line_height: text::LineHeight::default(),
                font: renderer.default_font(),
                align_x: text::Alignment::Default,
                align_y: alignment::Vertical::Top,
                shaping: text::Shaping::Advanced,
                wrapping: text::Wrapping::None,
                ellipsize: text::Ellipsize::None,
            }));
            state.content = self.text.clone();
            state.started = None;
        }
        let height = state.paragraph.as_ref().map_or(0.0, |p| p.min_bounds().height);
        layout::Node::new(limits.resolve(Length::Fill, Length::Shrink, Size::new(state.text_width(), height)))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &cosmic::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else { return };
        let state = tree.state.downcast_mut::<State>();
        if state.text_width() <= layout.bounds().width {
            state.started = None;
            return;
        }
        state.now = Some(*now);
        state.started.get_or_insert(*now);
        match state.offset() {
            (_, Some(resume)) => shell.request_redraw_at(resume),
            _ => shell.request_redraw(),
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut cosmic::Renderer,
        _theme: &cosmic::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let Some(paragraph) = &state.paragraph else { return };
        let bounds = layout.bounds();
        let width = state.text_width();

        if width <= bounds.width {
            renderer.fill_paragraph(paragraph, bounds.position(), style.text_color, bounds);
            return;
        }

        // Ao andar texto + espaço, a segunda cópia ocupa exatamente o lugar da primeira,
        // então o recomeço do ciclo não aparece na tela.
        let (offset, _) = state.offset();
        renderer.with_layer(bounds, |renderer| {
            let first = Point::new(bounds.x - offset, bounds.y);
            renderer.fill_paragraph(paragraph, first, style.text_color, bounds);
            let second = Point::new(first.x + width + GAP, bounds.y);
            renderer.fill_paragraph(paragraph, second, style.text_color, bounds);
        });
    }
}

impl<'a, Message: 'a> From<Marquee> for cosmic::Element<'a, Message> {
    fn from(marquee: Marquee) -> Self {
        cosmic::Element::new(marquee)
    }
}
