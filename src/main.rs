mod app;
mod base;
mod map;
mod messages;
mod robots;
mod simulation;
mod ui;

use app::App;

fn main() -> anyhow::Result<()> {
    let mut app = App::new(60, 30);
    app.run()
}
