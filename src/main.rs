use macroquad::prelude::*;

mod road;
mod vehicles;
mod traffic_light;
mod spawning;

// use road_intersection::*;
use road::*;
use traffic_light::*;
use spawning::{handle_input, Spawner};
use vehicles::Vehicle;

#[macroquad::main(conf_wind)]
async fn main() {
    let mut timer = 0.0;
    let duration = 5.0;

    let mut north_south_green = true;

    let mut spawner = Spawner::new();
    // Vehicles currently in the simulation.
    let mut vehicles: Vec<Vehicle> = Vec::new();

//     loop {
//         if !handle_input(&mut vehicles) {
//             break;
//         }

//         let dt = get_frame_time();

//         update_traffic_lights(
//             &mut timer,
//             duration,
//             &mut north_south_green,
//         );

//         // Update all vehicles.
//         for vehicle in &mut vehicles {
//             let light = state_for_approach(
//                 vehicle.direction,
//                 north_south_green,
//             );

//             vehicle.update(dt, light);
//         }

//         // Remove vehicles that have left the screen.
//         vehicles.retain(|vehicle| !vehicle.is_off_screen());

//         clear_background(BLACK);

//         draw_roads();
//         draw_traffic_lights(north_south_green);

//         for vehicle in &vehicles {
//             vehicle.render();
//         }

//         next_frame().await;
//     }
    loop {
        let dt = get_frame_time();

        if !handle_input(&mut spawner, &mut vehicles) {
            break;
        }

        spawner.update(dt);

        update_traffic_lights(
            &mut timer,
            duration,
            &mut north_south_green,
        );

        for vehicle in &mut vehicles {
            let light = state_for_approach(
                vehicle.direction,
                north_south_green,
            );

            vehicle.update(dt, light);
        }

        vehicles.retain(|v| !v.is_off_screen());

        clear_background(BLACK);

        draw_roads();
        draw_traffic_lights(north_south_green);

        for vehicle in &vehicles {
            vehicle.render();
        }

        next_frame().await;
    }
}

fn conf_wind() -> Conf {
    Conf {
        window_height: 700,
        window_width: 700,
        window_resizable: false,
        ..Default::default()
    }
}