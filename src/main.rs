use macroquad::prelude::*;

#[macroquad::main("Procedural gen")]
async fn main() {
    loop {
        clear_background(Color::from_rgba(18, 22, 28, 255));
        draw_text("ready", 24.0, 40.0, 32.0, WHITE);
        next_frame().await;
    }
}
