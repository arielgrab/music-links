mod app;
mod marquee;

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<app::AppModel>(())
}
