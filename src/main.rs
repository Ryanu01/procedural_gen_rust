use macroquad::prelude::*;

use crate::world::World;
mod terrain;
mod world;
#[macroquad::main("Procedural gen")]
async fn main() {
    let world = World::generate(62, 64, 32);

    println!("Seed: {}", world.seed);
    println!("{}", world.to_ascii());
    loop {
        clear_background(Color::from_rgba(18, 22, 28, 255));
        draw_text("ready", 24.0, 40.0, 32.0, WHITE);
        next_frame().await;
    }
}
