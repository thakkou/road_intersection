use macroquad::prelude::*;

pub enum Direction {
    North,
    South,
    East,
    West,
}

pub enum Route {
    Left,
    Straight,
    Right,
}

impl Route {
    fn color(self) -> Color {
        match self {
            Route::Left => YELLOW,
            Route::Straight => BLUE,
            Route::Right => ORANGE,
        }
    }
}

pub fn draw_vehicle(x: f32, y: f32, route: Route, direction: Direction) {
    let color = route.color();

    match direction {
        Direction::North => {
            draw_rectangle(x, y, 20.0, 35.0, color);

            // Roues
            draw_rectangle(x - 3.0, y + 5.0, 3.0, 9.0, BLACK);
            draw_rectangle(x + 20.0, y + 5.0, 3.0, 9.0, BLACK);
            draw_rectangle(x - 3.0, y + 23.0, 3.0, 9.0, BLACK);
            draw_rectangle(x + 20.0, y + 23.0, 3.0, 9.0, BLACK);

            // Pare-brise
            draw_rectangle(x + 4.0, y + 6.0, 12.0, 8.0, SKYBLUE);

            // Vitre arrière
            draw_rectangle(x + 4.0, y + 22.0, 12.0, 7.0, SKYBLUE);
        }

        Direction::South => {
            draw_rectangle(x, y, 20.0, 35.0, color);

            draw_rectangle(x - 3.0, y + 5.0, 3.0, 9.0, BLACK);
            draw_rectangle(x + 20.0, y + 5.0, 3.0, 9.0, BLACK);
            draw_rectangle(x - 3.0, y + 23.0, 3.0, 9.0, BLACK);
            draw_rectangle(x + 20.0, y + 23.0, 3.0, 9.0, BLACK);

            // Pare-brise à l'avant
            draw_rectangle(x + 4.0, y + 22.0, 12.0, 8.0, SKYBLUE);

            // Vitre arrière
            draw_rectangle(x + 4.0, y + 5.0, 12.0, 7.0, SKYBLUE);
        }

        Direction::East => {
            draw_rectangle(x, y, 35.0, 20.0, color);

            draw_rectangle(x + 5.0, y - 3.0, 9.0, 3.0, BLACK);
            draw_rectangle(x + 23.0, y - 3.0, 9.0, 3.0, BLACK);
            draw_rectangle(x + 5.0, y + 20.0, 9.0, 3.0, BLACK);
            draw_rectangle(x + 23.0, y + 20.0, 9.0, 3.0, BLACK);

            draw_rectangle(x + 22.0, y + 4.0, 8.0, 12.0, SKYBLUE);
            draw_rectangle(x + 5.0, y + 4.0, 7.0, 12.0, SKYBLUE);
        }

        Direction::West => {
            draw_rectangle(x, y, 35.0, 20.0, color);

            draw_rectangle(x + 5.0, y - 3.0, 9.0, 3.0, BLACK);
            draw_rectangle(x + 23.0, y - 3.0, 9.0, 3.0, BLACK);
            draw_rectangle(x + 5.0, y + 20.0, 9.0, 3.0, BLACK);
            draw_rectangle(x + 23.0, y + 20.0, 9.0, 3.0, BLACK);

            draw_rectangle(x + 5.0, y + 4.0, 8.0, 12.0, SKYBLUE);
            draw_rectangle(x + 23.0, y + 4.0, 7.0, 12.0, SKYBLUE);
        }
    }
}
