use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::road::spawn_position;
use crate::vehicles::{Direction, Route, Vehicle};

// Vehicle dimensions from Vehicle::render().
const VEHICLE_LENGTH: f32 = 38.0;

// Minimum empty space between two vehicles.
const SAFE_GAP: f32 = 20.0;

const MIN_SPAWN_DISTANCE: f32 = VEHICLE_LENGTH + SAFE_GAP;

// Generate a random route.
fn random_route() -> Route {
    match gen_range(0, 3) {
        0 => Route::Straight,
        1 => Route::Left,
        _ => Route::Right,
    }
}

// Generate a random direction.
fn random_direction() -> Direction {
    match gen_range(0, 4) {
        0 => Direction::North,
        1 => Direction::South,
        2 => Direction::East,
        _ => Direction::West,
    }
}

// Check whether there is enough room to spawn another vehicle.
fn can_spawn(direction: Direction, vehicles: &[Vehicle]) -> bool {
    vehicles.iter().all(|vehicle| {
        // Only check vehicles belonging to the same incoming lane.
        if vehicle.direction != direction {
            return true;
        }

        // Calculate how far the existing vehicle is from this lane's
        // spawn point, measured in the direction of incoming traffic.
        let distance = match direction {
            Direction::North => screen_height() - vehicle.y,
            Direction::South => vehicle.y,
            Direction::East => vehicle.x,
            Direction::West => screen_width() - vehicle.x,
        };

        // Vehicles that have already passed the spawn edge don't matter.
        distance < 0.0 || distance >= MIN_SPAWN_DISTANCE
    })
}

// Create a vehicle if the spawn point is clear.
pub fn spawn_vehicle(direction: Direction, vehicles: &mut Vec<Vehicle>) {
    if !can_spawn(direction, vehicles) {
        return;
    }

    let (x, y) = spawn_position(direction);

    vehicles.push(Vehicle::new(x, y, direction, random_route()));
}

// Handle keyboard input.
pub fn handle_input(vehicles: &mut Vec<Vehicle>) -> bool {
    if is_key_pressed(KeyCode::Escape) {
        return false;
    }

    if is_key_pressed(KeyCode::Up) {
        spawn_vehicle(Direction::South, vehicles);
    }

    if is_key_pressed(KeyCode::Down) {
        spawn_vehicle(Direction::North, vehicles);
    }

    if is_key_pressed(KeyCode::Right) {
        spawn_vehicle(Direction::West, vehicles);
    }

    if is_key_pressed(KeyCode::Left) {
        spawn_vehicle(Direction::East, vehicles);
    }

    if is_key_pressed(KeyCode::R) {
        spawn_vehicle(random_direction(), vehicles);
    }

    true
}