use macroquad::prelude::*;

use crate::{
    render::{build_map_texture, draw_world},
    view::{View, viewport},
    world::World,
};

mod render;
mod terrain;
mod view;
mod world;

const WORLD_WIDTH: usize = 64;
const WORLD_HEIGHT: usize = 32;
const INITIAL_SEED: u32 = 42;

#[macroquad::main("Procedural gen")]
async fn main() {
    rand::srand((macroquad::miniquad::date::now() * 1000.0) as u64);

    let mut world = World::generate(INITIAL_SEED, WORLD_WIDTH, WORLD_HEIGHT);
    let mut map_texture = build_map_texture(&world);
    let mut view = View::fit(&world, viewport());

    println!("Seed: {}", world.seed);
    println!("{}", world.to_ascii());

    loop {
        if is_key_pressed(KeyCode::R) {
            let seed = rand::gen_range(1, u32::MAX);

            world = World::generate(seed, WORLD_WIDTH, WORLD_HEIGHT);
            map_texture = build_map_texture(&world);
            view = View::fit(&world, viewport());

            println!("Seed: {}", world.seed);
            println!("{}", world.to_ascii());
        }

        if is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::Home) {
            view = View::fit(&world, viewport());
        }

        view.update(&world);

        clear_background(Color::from_rgba(18, 22, 28, 255));
        draw_world(&map_texture, &world, &view);
        next_frame().await;
    }
}
