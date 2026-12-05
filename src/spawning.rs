use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::road::spawn_position;
use crate::vehicles::{Direction, Route, Vehicle};

// Vehicle dimensions from Vehicle::render().
const VEHICLE_LENGTH: f32 = 38.0;
// Minimum empty space between two vehicles.
const SAFE_GAP: f32 = 20.0;
const MIN_SPAWN_DISTANCE: f32 = VEHICLE_LENGTH + SAFE_GAP;

const SPAWN_COOLDOWN: f32 = 1.0;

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
pub fn handle_input(
    spawner: &mut Spawner,
    vehicles: &mut Vec<Vehicle>,
) -> bool {
    if is_key_pressed(KeyCode::Escape) {
        return false;
    }

    if is_key_pressed(KeyCode::Up) {
        spawner.spawn(Direction::South, vehicles);
    }

    if is_key_pressed(KeyCode::Down) {
        spawner.spawn(Direction::North, vehicles);
    }

    if is_key_pressed(KeyCode::Right) {
        spawner.spawn(Direction::West, vehicles);
    }

    if is_key_pressed(KeyCode::Left) {
        spawner.spawn(Direction::East, vehicles);
    }

    if is_key_pressed(KeyCode::R) {
        let direction = match gen_range(0, 4) {
            0 => Direction::North,
            1 => Direction::South,
            2 => Direction::East,
            _ => Direction::West,
        };

        spawner.spawn(direction, vehicles);
    }

    true
}

// ------------------------------------------------

pub struct Spawner {
    cooldowns: [f32; 4],
}

impl Spawner {
    pub fn new() -> Self {
        Self {
            cooldowns: [0.0; 4],
        }
    }

    fn direction_index(direction: Direction) -> usize {
        match direction {
            Direction::North => 0,
            Direction::South => 1,
            Direction::East => 2,
            Direction::West => 3,
        }
    }

    pub fn update(&mut self, dt: f32) {
        for cooldown in &mut self.cooldowns {
            *cooldown = (*cooldown - dt).max(0.0);
        }
    }

    fn can_spawn(&self, direction: Direction, vehicles: &[Vehicle]) -> bool {
        let index = Self::direction_index(direction);

        if self.cooldowns[index] > 0.0 {
            return false;
        }

        vehicles.iter().all(|vehicle| {
            if vehicle.direction != direction {
                return true;
            }

            // Distance from the spawn edge.
            let distance = match direction {
                Direction::North => vehicle.y,
                Direction::South => screen_height() - vehicle.y,
                Direction::East => screen_width() - vehicle.x,
                Direction::West => vehicle.x,
            };

            distance >= MIN_SPAWN_DISTANCE
        })
    }

    pub fn spawn(
        &mut self,
        direction: Direction,
        vehicles: &mut Vec<Vehicle>,
    ) {
        if !self.can_spawn(direction, vehicles) {
            return;
        }

        let (x, y) = spawn_position(direction);

        let route = match gen_range(0, 3) {
            0 => Route::Straight,
            1 => Route::Left,
            _ => Route::Right,
        };

        vehicles.push(Vehicle::new(x, y, direction, route));

        let index = Self::direction_index(direction);
        self.cooldowns[index] = SPAWN_COOLDOWN;
    }
}