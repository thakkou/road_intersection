use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Route {
    Straight,
    Left,
    Right,
}

pub struct Vehicle {
    pub x: f32,
    pub y: f32,
    pub direction: Direction,
    pub route: Route,
}

impl Vehicle {
    pub fn new(x: f32, y: f32, direction: Direction, route: Route) -> Self {
        Self { x, y, direction, route }
    }

    pub fn color(&self) -> Color {
        match self.route {
            Route::Straight => Color::from_rgba(40, 150, 255, 255),
            Route::Left => Color::from_rgba(255, 210, 30, 255),
            Route::Right => Color::from_rgba(200, 70, 220, 255),
        }
    }

    pub fn render(&self) {
        let color = self.color();

        let (width, height) = match self.direction {
            Direction::North | Direction::South => (22.0, 38.0),
            Direction::East | Direction::West => (38.0, 22.0),
        };

        draw_rectangle(self.x - width / 2.0, self.y - height / 2.0, width, height, color);

        let windshield = match self.direction {
            Direction::North | Direction::South => (self.x - 7.0, self.y - 5.0, 14.0, 10.0),
            Direction::East | Direction::West => (self.x - 5.0, self.y - 7.0, 10.0, 14.0),
        };

        draw_rectangle(windshield.0, windshield.1, windshield.2, windshield.3, Color::from_rgba(35, 35, 45, 255));
    }
}