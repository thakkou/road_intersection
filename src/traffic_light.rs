use crate::vehicles::Direction;
use macroquad::prelude::*;

const LIGHT_OFFSET: f32 = 115.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LightState {
    Red,
    Green,
}

// Time during which every light is red so the intersection can empty.
pub const CLEARANCE: f64 = 2.0;

pub fn update_traffic_lights(
    timer: &mut f64,
    duration: f64,
    north_south_green: &mut bool,
    all_red: &mut bool,
) {
    *timer += get_frame_time() as f64;

    if !*all_red && *timer >= duration {
        // Green phase over: everybody stops while the box clears.
        *all_red = true;
        *timer = 0.0;
    } else if *all_red && *timer >= CLEARANCE {
        *all_red = false;
        *timer = 0.0;
        *north_south_green = !*north_south_green;
    }
}

pub fn state_for_approach(direction: Direction, north_south_green: bool, all_red: bool) -> LightState {
    if all_red {
        return LightState::Red;
    }

    let north_south_approach = matches!(direction, Direction::North | Direction::South);
    let green = north_south_green == north_south_approach;

    if green {
        LightState::Green
    } else {
        LightState::Red
    }
}

pub fn draw_light(x: f32, y: f32, state: LightState) {
    draw_rectangle(x - 10.0, y - 10.0, 20.0, 20.0, Color::from_rgba(25, 25, 25, 255));

    let color = match state {
        LightState::Red => RED,
        LightState::Green => GREEN,
    };

    draw_circle(x, y, 6.0, color);
}

pub fn traffic_light_position(direction: Direction) -> (f32, f32) {
    let centre_x = screen_width() / 2.0;
    let centre_y = screen_height() / 2.0;

    match direction {
        Direction::North => (centre_x - LIGHT_OFFSET, centre_y - LIGHT_OFFSET),
        Direction::South => (centre_x + LIGHT_OFFSET, centre_y + LIGHT_OFFSET),
        Direction::West => (centre_x - LIGHT_OFFSET, centre_y + LIGHT_OFFSET),
        Direction::East => (centre_x + LIGHT_OFFSET, centre_y - LIGHT_OFFSET),
    }
}

pub fn draw_traffic_lights(north_south_green: bool, all_red: bool) {
    let approaches = [
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ];

    for direction in approaches {
        let (x, y) = traffic_light_position(direction);
        draw_light(x, y, state_for_approach(direction, north_south_green, all_red));
    }
}