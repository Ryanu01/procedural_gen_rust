use macroquad::prelude::*;

use crate::{
    render::{build_map_texture, draw_world},
    world::World,
};
mod render;
mod terrain;
mod world;
#[macroquad::main("Procedural gen")]
async fn main() {
    let world = World::generate(42, 64, 32);
    let map_texture = build_map_texture(&world);
    println!("Seed: {}", world.seed);
    println!("{}", world.to_ascii());
    loop {
        clear_background(Color::from_rgba(18, 22, 28, 255));
        draw_world(&map_texture, &world);
        next_frame().await;
    }
}
