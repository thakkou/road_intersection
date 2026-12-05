
mod road;
mod vehicles;
mod traffic_light;

use macroquad::prelude::*;
use road::*;
use traffic_light::*;
use vehicles::{Direction, Route, Vehicle};

#[macroquad::main(conf_wind)]
async fn main() {
    let mut timer = 0.0;
    let duration = 5.0;

    // Tests d vehicules
    let mut north_south_green = true;
    let centre_x = screen_width() / 2.0;
    let centre_y = screen_height() / 2.0;
    let test_vehicle_offset = ROAD_WIDTH * 3.0 / 8.0;
    let test_vehicles = [
        Vehicle::new(centre_x - test_vehicle_offset, centre_y - 150.0, Direction::North, Route::Straight),
        Vehicle::new(centre_x + test_vehicle_offset, centre_y + 150.0, Direction::South, Route::Left),
        Vehicle::new(centre_x - 150.0, centre_y + test_vehicle_offset, Direction::West, Route::Right),
        Vehicle::new(centre_x + 150.0, centre_y - test_vehicle_offset, Direction::East, Route::Straight),
    ];

    loop {
        clear_background(BLACK);

        update_traffic_lights(&mut timer, duration, &mut north_south_green);

        draw_roads();

        draw_traffic_lights(north_south_green);

        //Test
        for vehicle in &test_vehicles {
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
