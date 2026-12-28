use crate::terrain::TerrainNoise;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Water,
    Sand,
    Grass,
    Forest,
    Rock,
    Snow,
}

impl Tile {
    pub fn glyph(self) -> char {
        match self {
            Tile::Water => '~',
            Tile::Sand => '.',
            Tile::Grass => ',',
            Tile::Forest => 'T',
            Tile::Rock => '#',
            Tile::Snow => '*',
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    pub seed: u32,
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<Tile>,
}

impl World {
    pub fn generate(seed: u32, width: usize, height: usize) -> Self {
        let noise = TerrainNoise::new(seed);
        let mut tiles = Vec::with_capacity(width * height);

        for y in 0..height {
            for x in 0..width {
                let elevation = noise.elevation(x, y);
                let moisture = noise.moisture(x, y);
                tiles.push(classify(elevation, moisture));
            }
        }

        Self {
            seed,
            width,
            height,
            tiles,
        }
    }

    pub fn tile(&self, x: usize, y: usize) -> Tile {
        self.tiles[y * self.width + x]
    }

    pub fn to_ascii(&self) -> String {
        let mut output = String::with_capacity(self.height * (self.width + 1));

        for y in 0..self.height {
            for x in 0..self.width {
                output.push(self.tile(x, y).glyph());
            }
            output.push('\n');
        }

        output
    }
}

fn classify(elevation: f64, moisture: f64) -> Tile {
    if elevation < 0.32 {
        Tile::Water
    } else if elevation < 0.36 {
        Tile::Sand
    } else if elevation > 0.78 {
        Tile::Snow
    } else if elevation > 0.66 {
        Tile::Rock
    } else if moisture > 0.55 {
        Tile::Forest
    } else {
        Tile::Grass
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_produces_same_world() {
        let a = World::generate(42, 64, 32);
        let b = World::generate(42, 64, 32);
        assert_eq!(a, b);
    }

    #[test]
    fn different_seeds_produce_different_worlds() {
        let a = World::generate(42, 64, 32);
        let b = World::generate(43, 64, 32);
        assert_ne!(a.tiles, b.tiles);
    }

    #[test]
    fn tile_lookup_uses_row_major_order() {
        let world = World::generate(42, 8, 4);

        for y in 0..world.height {
            for x in 0..world.width {
                assert_eq!(world.tile(x, y), world.tiles[y * world.width + x]);
            }
        }
    }
}
