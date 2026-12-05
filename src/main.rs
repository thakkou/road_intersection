mod road;
mod traffic_light;
mod vehicles;

use macroquad::prelude::*;
use road::*;
use vehicles::{draw_vehicle, Direction, Route};

#[macroquad::main(conf_wind)]
async fn main() {
    loop {
        clear_background(BLACK);
        draw_roads();
        let centre_x = screen_width() / 2.0;
        let centre_y = screen_height() / 2.0;

        draw_vehicle(centre_x + 65.0, centre_y + 175.0, Route::Left, Direction::North);
        draw_vehicle(centre_x - 85.0, centre_y - 225.0, Route::Straight, Direction::South);
        draw_vehicle(centre_x - 235.0, centre_y + 65.0, Route::Right, Direction::East);
        draw_vehicle(centre_x + 165.0, centre_y - 85.0, Route::Left, Direction::West);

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
