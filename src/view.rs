use macroquad::prelude::*;

use crate::world::World;

pub const MIN_ZOOM: f32 = 3.0;
pub const MAX_ZOOM: f32 = 96.0;

const FIT_MARGIN: f32 = 32.0;
const PAN_SPEED: f32 = 420.0;
const ZOOM_BASE: f32 = 1.1;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub center: Vec2,
    pub zoom: f32,
    last_mouse: Option<Vec2>,
}

pub fn viewport() -> Vec2 {
    vec2(screen_width(), screen_height())
}

impl View {
    pub fn fit(world: &World, viewport: Vec2) -> Self {
        let world_size = vec2(world.width as f32, world.height as f32);
        let available = (viewport - Vec2::splat(FIT_MARGIN * 2.0)).max(Vec2::splat(1.0));
        let zoom = (available.x / world_size.x)
            .min(available.y / world_size.y)
            .clamp(MIN_ZOOM, MAX_ZOOM);

        Self {
            center: world_size * 0.5,
            zoom,
            last_mouse: None,
        }
    }

    pub fn update(&mut self, world: &World) {
        let viewport = viewport();
        let dt = get_frame_time().min(0.1);

        let horizontal = axis(
            is_key_down(KeyCode::D) || is_key_down(KeyCode::Right),
            is_key_down(KeyCode::A) || is_key_down(KeyCode::Left),
        );
        let vertical = axis(
            is_key_down(KeyCode::S) || is_key_down(KeyCode::Down),
            is_key_down(KeyCode::W) || is_key_down(KeyCode::Up),
        );

        let direction = vec2(horizontal, vertical);
        if direction != Vec2::ZERO {
            self.center += direction.normalize() * PAN_SPEED * dt / self.zoom;
        }

        let (mx, my) = mouse_position();
        let mouse = vec2(mx, my);
        if is_mouse_button_down(MouseButton::Left) {
            if let Some(last) = self.last_mouse {
                self.center -= (mouse - last) / self.zoom;
            }
            self.last_mouse = Some(mouse);
        } else {
            self.last_mouse = None;
        }

        let scroll = mouse_wheel().1;
        if scroll != 0.0 {
            self.zoom_at(ZOOM_BASE.powf(scroll), mouse, viewport);
        }

        self.clamp_to(world, viewport);
    }

    pub fn zoom_at(&mut self, factor: f32, cursor: Vec2, viewport: Vec2) {
        let offset = cursor - viewport * 0.5;
        let world_before = self.center + offset / self.zoom;

        self.zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        self.center = world_before - offset / self.zoom;
    }

    fn clamp_to(&mut self, world: &World, viewport: Vec2) {
        let visible = viewport / self.zoom;
        self.center.x = clamp_axis(self.center.x, world.width as f32, visible.x);
        self.center.y = clamp_axis(self.center.y, world.height as f32, visible.y);
    }
}

fn axis(positive: bool, negative: bool) -> f32 {
    match (positive, negative) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    }
}

fn clamp_axis(center: f32, world_length: f32, visible_length: f32) -> f32 {
    let half = visible_length * 0.5;
    if visible_length >= world_length {
        center.clamp(world_length - half, half)
    } else {
        center.clamp(half, world_length - half)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;

    #[test]
    fn fit_centers_and_fits_world() {
        let world = World::generate(42, 64, 32);
        let viewport = vec2(800.0, 600.0);
        let view = View::fit(&world, viewport);

        assert_eq!(view.center, vec2(32.0, 16.0));
        assert!(view.zoom * world.width as f32 <= viewport.x - FIT_MARGIN * 2.0 + 1e-4);
        assert!(view.zoom * world.height as f32 <= viewport.y - FIT_MARGIN * 2.0 + 1e-4);
    }

    #[test]
    fn zoom_keeps_world_point_under_cursor() {
        let viewport = vec2(800.0, 600.0);
        let cursor = vec2(260.0, 180.0);
        let mut view = View {
            center: vec2(32.0, 16.0),
            zoom: 12.0,
            last_mouse: None,
        };

        let offset = cursor - viewport * 0.5;
        let world_before = view.center + offset / view.zoom;

        view.zoom_at(1.5, cursor, viewport);

        let world_after = view.center + offset / view.zoom;
        assert!((world_before - world_after).length() < 1e-4);
    }

    #[test]
    fn zoom_respects_limits() {
        let viewport = vec2(800.0, 600.0);
        let mut view = View {
            center: vec2(32.0, 16.0),
            zoom: MAX_ZOOM,
            last_mouse: None,
        };

        view.zoom_at(10.0, vec2(0.0, 0.0), viewport);
        assert_eq!(view.zoom, MAX_ZOOM);

        let mut view = View {
            center: vec2(32.0, 16.0),
            zoom: MIN_ZOOM,
            last_mouse: None,
        };

        view.zoom_at(0.01, vec2(0.0, 0.0), viewport);
        assert_eq!(view.zoom, MIN_ZOOM);
    }

    #[test]
    fn clamp_axis_keeps_fitting_world_inside_viewport() {
        assert_eq!(clamp_axis(0.0, 64.0, 70.0), 29.0);
        assert_eq!(clamp_axis(32.0, 64.0, 70.0), 32.0);
        assert_eq!(clamp_axis(100.0, 64.0, 70.0), 35.0);
    }

    #[test]
    fn clamp_axis_keeps_large_world_covering_viewport() {
        assert_eq!(clamp_axis(-4.0, 64.0, 20.0), 10.0);
        assert_eq!(clamp_axis(32.0, 64.0, 20.0), 32.0);
        assert_eq!(clamp_axis(100.0, 64.0, 20.0), 54.0);
    }
}
