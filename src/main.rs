mod road;
mod traffic_light;

use macroquad::prelude::*;
use road::*;

#[macroquad::main(conf_wind)]
async fn main() {
    loop {
        clear_background(BLACK);
        draw_roads();

        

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
