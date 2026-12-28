use macroquad::prelude::*;

use crate::{
    view::View,
    world::{Tile, World},
};

pub fn tile_color(tile: Tile) -> Color {
    match tile {
        Tile::Water => Color::from_rgba(58, 110, 165, 255),
        Tile::Sand => Color::from_rgba(214, 194, 132, 255),
        Tile::Grass => Color::from_rgba(95, 159, 83, 255),
        Tile::Forest => Color::from_rgba(45, 106, 68, 255),
        Tile::Rock => Color::from_rgba(120, 120, 125, 255),
        Tile::Snow => Color::from_rgba(235, 240, 245, 255),
    }
}

pub fn build_map_texture(world: &World) -> Texture2D {
    let mut image = Image::gen_image_color(
        world.width as u16,
        world.height as u16,
        Color::from_rgba(0, 0, 0, 0),
    );

    for y in 0..world.height {
        for x in 0..world.width {
            image.set_pixel(x as u32, y as u32, tile_color(world.tile(x, y)));
        }
    }

    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    texture
}

pub fn draw_world(texture: &Texture2D, world: &World, view: &View) {
    let map_size = vec2(world.width as f32, world.height as f32) * view.zoom;
    let origin = vec2(screen_width(), screen_height()) * 0.5 - view.center * view.zoom;

    draw_texture_ex(
        texture,
        origin.x,
        origin.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(map_size),
            ..Default::default()
        },
    );

    draw_text(format!("Seed: {}", world.seed), 16.0, 28.0, 24.0, WHITE);
    draw_text(
        "R: new world | WASD/drag: pan | Wheel: zoom | F: reset view",
        16.0,
        52.0,
        20.0,
        Color::from_rgba(180, 186, 196, 255),
    );
}
