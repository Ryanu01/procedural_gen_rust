use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

pub struct TerrainNoise {
    elevation: Fbm<Perlin>,
    moisture: Fbm<Perlin>,
}

impl TerrainNoise {
    pub fn new(seed: u32) -> Self {
        Self {
            elevation: Fbm::<Perlin>::new(seed)
                .set_octaves(5)
                .set_frequency(1.0 / 48.0)
                .set_persistence(0.5)
                .set_lacunarity(2.0),
            moisture: Fbm::<Perlin>::new(seed.wrapping_add(1))
                .set_octaves(4)
                .set_frequency(1.0 / 64.0)
                .set_persistence(0.5)
                .set_lacunarity(2.0),
        }
    }

    pub fn elevation(&self, x: usize, y: usize) -> f64 {
        sample(&self.elevation, x, y)
    }

    pub fn moisture(&self, x: usize, y: usize) -> f64 {
        sample(&self.moisture, x, y)
    }
}

fn sample(noise: &Fbm<Perlin>, x: usize, y: usize) -> f64 {
    let value = noise.get([x as f64, y as f64]);
    ((value + 1.0) * 0.5).clamp(0.0, 1.0)
}
