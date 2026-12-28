use macroquad::prelude::*;

use crate::{
    render::{build_map_texture, draw_world},
    world::World,
};
mod render;
mod terrain;
mod world;

const WORLD_WIDTH: usize = 64;
const WORLD_HEIGHT: usize = 32;
const INITIAL_SEED: u32 = 42;

#[macroquad::main("Procedural gen")]
async fn main() {
    let mut world = World::generate(INITIAL_SEED, WORLD_WIDTH, WORLD_HEIGHT);
    let mut map_texture = build_map_texture(&world);
    println!("Seed: {}", world.seed);
    println!("{}", world.to_ascii());
    loop {
        if is_key_pressed(KeyCode::R) {
            let seed = rand::gen_range(1, u32::MAX);

            world = World::generate(seed, WORLD_WIDTH, WORLD_HEIGHT);
            map_texture = build_map_texture(&world);

            println!("Seed: {}", world.seed);
            println!("{}", world.to_ascii());
        }

        clear_background(Color::from_rgba(18, 22, 28, 255));
        draw_world(&map_texture, &world);
        next_frame().await;
    }
}
