use macroquad::prelude::*;

pub fn draw_traffic_lights(centre_x: f32, centre_y: f32) {
    draw_signal(centre_x - 95.0, centre_y - 145.0, true);

    draw_signal(centre_x + 75.0, centre_y + 105.0, true);

    draw_signal(centre_x - 145.0, centre_y + 75.0, false);

    draw_signal(centre_x + 105.0, centre_y - 95.0, false);
}

fn draw_signal(x: f32, y: f32, vertical: bool) {
    if vertical {
        draw_rectangle(x, y, 20.0, 40.0, BLACK);
        draw_circle(x + 10.0, y + 10.0, 6.0, RED);
        draw_circle(x + 10.0, y + 30.0, 6.0, GREEN);
    } else {
        draw_rectangle(x, y, 40.0, 20.0, BLACK);
        draw_circle(x + 10.0, y + 10.0, 6.0, RED);
        draw_circle(x + 30.0, y + 10.0, 6.0, GREEN);
    }
}
