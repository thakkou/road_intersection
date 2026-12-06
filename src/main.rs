// Shared integration: connects the event, display, and logic modules.
// Gameplay coordination stays here; avoid placing role-specific implementations here.
use macroquad::prelude::*;

mod config;
mod priority;
mod road;
mod spawning;
mod traffic_light;
mod vehicles;

use config::{WINDOW_HEIGHT, WINDOW_WIDTH};
use road::draw_roads;
use spawning::{Spawner, handle_input};
use traffic_light::{TrafficController, draw_traffic_lights};
use vehicles::Vehicle;

#[macroquad::main(conf_wind)]
async fn main() {
    let mut spawner = Spawner::new();
    let mut controller = TrafficController::new();

    // Vehicles currently in the simulation.
    let mut vehicles: Vec<Vehicle> = Vec::new();

    loop {
        let dt = get_frame_time();

        if !handle_input(&mut spawner, &mut vehicles) {
            break;
        }

        spawner.update(dt);

        // Re-evaluates priorities and advances the light phases.
        controller.update(dt, &vehicles);

        // Work out who is in front of whom before mutating anything.
        let leaders: Vec<Option<f32>> = vehicles
            .iter()
            .map(|v| v.leader_position(&vehicles))
            .collect();

        for (vehicle, leader) in vehicles.iter_mut().zip(leaders) {
            let light = controller.light_for(vehicle.direction);
            vehicle.update(dt, light, leader);
        }

        vehicles.retain(|v| !v.is_off_screen());

        clear_background(BLACK);

        draw_roads();
        draw_traffic_lights(&controller);

        for vehicle in &vehicles {
            vehicle.render();
        }

        next_frame().await;
    }
}

fn conf_wind() -> Conf {
    Conf {
        window_height: WINDOW_HEIGHT as i32,
        window_width: WINDOW_WIDTH as i32,
        window_resizable: false,
        ..Default::default()
    }
}
