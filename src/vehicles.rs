use macroquad::prelude::*;

// use crate::road::stop_line_position;
// use crate::traffic_light::LightState;

use crate::road::{stop_line_position, ROAD_WIDTH};
use crate::traffic_light::LightState;

const SPEED: f32 = 150.0;
const HALF_LENGTH: f32 = 19.0;
const LANE_OFFSET: f32 = ROAD_WIDTH / 4.0;
const TURN_CONTROL_DISTANCE: f32 = 70.0;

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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MovementState {
    Approaching,
    Turning,
    Exiting,
}

fn initial_direction(direction: Direction) -> Vec2 {
    match direction {
        Direction::North => vec2(0.0, 1.0),
        Direction::South => vec2(0.0, -1.0),
        Direction::East => vec2(-1.0, 0.0),
        Direction::West => vec2(1.0, 0.0),
    }
}

#[derive(Debug)]
pub struct Vehicle {
    pub x: f32,
    pub y: f32,
    pub direction: Direction,
    pub route: Route,

    pub state: MovementState,
    
    pub path: Option<[Vec2; 3]>, // 4
    pub path_progress: f32,
    pub path_length: f32,

    pub heading: Vec2,
}

impl Vehicle {
    pub fn new(x: f32, y: f32, direction: Direction, route: Route) -> Self {
        // Self { x, y, direction, route }
        Self {
            x,
            y,
            direction,
            route,
            state: MovementState::Approaching,
            // entered_intersection: false,
            path: None,
            path_progress: 0.0,
            path_length: 0.0,
            heading: initial_direction(direction),
        }
    }


    fn initial_direction(&self) -> Vec2 {
        match self.direction {
            Direction::North => vec2(0.0, 1.0),
            Direction::South => vec2(0.0, -1.0),
            Direction::East => vec2(-1.0, 0.0),
            Direction::West => vec2(1.0, 0.0),
        }
    }

    // Direction in which the vehicle initially travels.
    fn movement_direction(&self) -> Vec2 {
        match self.direction {
            Direction::North => vec2(0.0, 1.0),
            Direction::South => vec2(0.0, -1.0),
            Direction::East => vec2(-1.0, 0.0),
            Direction::West => vec2(1.0, 0.0),
        }
    }

    // Position where the vehicle must stop before the intersection.
    fn stopping_position(&self) -> Vec2 {
        let (x, y) = stop_line_position(self.direction);
        let line = vec2(x, y);

        line - self.movement_direction() * HALF_LENGTH
    }

    // Calculate the direction after completing the selected route.
    // fn exit_direction(&self) -> Vec2 {
    //     let direction = self.movement_direction();

    //     match self.route {
    //         Route::Straight => direction,
    //         Route::Left => vec2(direction.y, -direction.x),
    //         Route::Right => vec2(-direction.y, direction.x),
    //     }
    // }
    fn exit_direction(&self) -> Vec2 {
        let incoming = self.initial_direction();

        match self.route {
            Route::Straight => incoming,
            Route::Left => vec2(incoming.y, -incoming.x),
            Route::Right => vec2(-incoming.y, incoming.x),
        }
    }

    // Calculate the point where the vehicle leaves the screen.
    fn exit_position(&self) -> Vec2 {
        let center = vec2(screen_width() / 2.0, screen_height() / 2.0);

        let direction = self.exit_direction();

        // Vehicles drive on the right side of their direction of travel.
        let right = vec2(-direction.y, direction.x);

        let lane_position = center + right * LANE_OFFSET;

        if direction.x > 0.0 {
            vec2(screen_width() + HALF_LENGTH, lane_position.y)
        } else if direction.x < 0.0 {
            vec2(-HALF_LENGTH, lane_position.y)
        } else if direction.y > 0.0 {
            vec2(lane_position.x, screen_height() + HALF_LENGTH)
        } else {
            vec2(lane_position.x, -HALF_LENGTH)
        }
    }

    // Start following the selected route.
    fn start_route(&mut self) {
        let start = vec2(self.x, self.y);

        let control = vec2(
            screen_width() / 2.0,
            screen_height() / 2.0,
        );

        let end = self.exit_position();

        let path = [start, control, end];

        // Approximate the length of the Bézier curve.
        let mut length = 0.0;
        let mut previous = start;

        for i in 1..=30 {
            let t = i as f32 / 30.0;
            let point = Self::bezier_point(path, t);

            length += previous.distance(point);
            previous = point;
        }

        self.path = Some(path);
        self.path_length = length;
        self.path_progress = 0.0;
        // self.entered_intersection = true;
    }

    // Calculate a point on a quadratic Bézier curve.
    fn bezier_point(path: [Vec2; 3], t: f32) -> Vec2 {
        let [start, control, end] = path;

        let inverse = 1.0 - t;

        start * (inverse * inverse)
            + control * (2.0 * inverse * t)
            + end * (t * t)
    }

    // Move along the selected route.
    fn follow_route(&mut self, dt: f32) {
        if let Some(path) = self.path {
            self.path_progress += (SPEED * dt) / self.path_length;
            self.path_progress = self.path_progress.min(1.0);

            let position = Self::bezier_point(path, self.path_progress);

            self.x = position.x;
            self.y = position.y;
        }
    }

    // fn move_towards(current: Vec2, target: Vec2, max_distance: f32) -> Vec2 {
    //     let difference = target - current;
    //     let distance = difference.length();

    //     if distance <= max_distance || distance == 0.0 {
    //         target
    //     } else {
    //         current + difference / distance * max_distance
    //     }
    // }
    fn move_towards(current: Vec2, target: Vec2, max_distance: f32) -> Vec2 {
        let difference = target - current;
        let distance = difference.length();

        if distance <= max_distance || distance == 0.0 {
            target
        } else {
            current + difference / distance * max_distance
        }
    }

    // Main vehicle update.
    // pub fn update(&mut self, dt: f32, light_state: LightState) {
    //     if self.entered_intersection {
    //         // Once inside, always finish crossing.
    //         self.follow_route(dt);
    //         return;
    //     }

    //     let current = vec2(self.x, self.y);
    //     let target = self.stopping_position();

    //     let distance = current.distance(target);
    //     let movement = SPEED * dt;

    //     // Red light: approach the stop line, but don't cross it.
    //     if light_state == LightState::Red {
    //         if distance > 0.1 {
    //             let new_position = Self::move_towards(current, target, movement); //current.move_towards(target, movement);

    //             self.x = new_position.x;
    //             self.y = new_position.y;
    //         }

    //         return;
    //     }

    //     // Green light: approach the stop line.
    //     if distance > movement {
    //         let new_position = Self::move_towards(current, target, movement); //current.move_towards(target, movement);

    //         self.x = new_position.x;
    //         self.y = new_position.y;
    //     } else {
    //         // Reached the intersection. Start following the route.
    //         self.x = target.x;
    //         self.y = target.y;

    //         self.start_route();
    //     }
    // }
    pub fn update(&mut self, dt: f32, light: LightState) {
        match self.state {
            MovementState::Approaching => {
                self.approach(dt, light);
            }

            MovementState::Turning => {
                self.follow_curve(dt);
            }

            MovementState::Exiting => {
                self.exit(dt);
            }
        }
    }

    pub fn is_off_screen(&self) -> bool {
        self.x < -HALF_LENGTH
            || self.x > screen_width() + HALF_LENGTH
            || self.y < -HALF_LENGTH
            || self.y > screen_height() + HALF_LENGTH
    }

    fn approach(&mut self, dt: f32, light: LightState) {
        let incoming = self.initial_direction();

        let (stop_x, stop_y) = stop_line_position(self.direction);

        // Vehicle center position when its front reaches the stop line.
        let stop_position =
            vec2(stop_x, stop_y) - incoming * HALF_LENGTH;

        let current = vec2(self.x, self.y);
        let distance = current.distance(stop_position);

        let movement = SPEED * dt;

        // Move towards the stop line without overshooting it.
        if distance > movement {
            let next = Self::move_towards(current, stop_position, movement);

            self.x = next.x;
            self.y = next.y;

            return;
        }

        // We have reached the stop line.
        self.x = stop_position.x;
        self.y = stop_position.y;

        // Red light: wait here.
        if light == LightState::Red {
            return;
        }

        // Green light: start the selected route.
        if self.route == Route::Straight {
            self.heading = incoming;
            self.state = MovementState::Exiting;
        } else {
            self.start_turn();
        }
    }

    fn follow_curve(&mut self, dt: f32) {
        let Some(path) = self.path else {
            return;
        };

        // Advance according to vehicle speed.
        self.path_progress += SPEED * dt / self.path_length;
        self.path_progress = self.path_progress.min(1.0);

        let t = self.path_progress;

        // Calculate new position.
        let position = Self::bezier_point(path, t);

        self.x = position.x;
        self.y = position.y;

        // Calculate orientation from the curve's tangent.
        let tangent = Self::bezier_tangent(path, t);

        if tangent.length_squared() > 0.0001 {
            self.heading = tangent.normalize();
        }

        // Curve completed.
        if self.path_progress >= 1.0 {
            self.heading = self.exit_direction();
            self.state = MovementState::Exiting;
            self.path = None;
        }
    }

    fn exit(&mut self, dt: f32) {
        let movement = self.heading * SPEED * dt;

        self.x += movement.x;
        self.y += movement.y;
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

    fn start_turn(&mut self) {
        let p0 = vec2(self.x, self.y);

        let incoming = self.initial_direction();
        let outgoing = self.exit_direction();

        let center = vec2(
            screen_width() / 2.0,
            screen_height() / 2.0,
        );

        // Right-hand side of the outgoing lane.
        let right = vec2(-outgoing.y, outgoing.x);

        // Position beyond the intersection boundary.
        let p3 = center
            + outgoing * (ROAD_WIDTH / 2.0 + HALF_LENGTH)
            + right * LANE_OFFSET;

        // Control points determine the entry and exit tangents.
        let p1 = p0 + incoming * TURN_CONTROL_DISTANCE;
        let p2 = p3 - outgoing * TURN_CONTROL_DISTANCE;

        let path = [p0, p1, p2, p3];

        // Approximate curve length.
        let mut length = 0.0;
        let mut previous = p0;

        for i in 1..=50 {
            let t = i as f32 / 50.0;
            let current = Self::bezier_point(path, t);

            length += previous.distance(current);
            previous = current;
        }

        self.path = Some(path);
        self.path_length = length.max(0.001);
        self.path_progress = 0.0;

        self.state = MovementState::Turning;
    }
}

// -----------------------------------------------

fn bezier_point(path: [Vec2; 4], t: f32) -> Vec2 {
    let [p0, p1, p2, p3] = path;

    let u = 1.0 - t;

    p0 * u.powi(3)
        + p1 * (3.0 * u.powi(2) * t)
        + p2 * (3.0 * u * t.powi(2))
        + p3 * t.powi(3)
}

fn bezier_tangent(path: [Vec2; 4], t: f32) -> Vec2 {
    let [p0, p1, p2, p3] = path;

    let u = 1.0 - t;

    (p1 - p0) * (3.0 * u.powi(2))
        + (p2 - p1) * (6.0 * u * t)
        + (p3 - p2) * (3.0 * t.powi(2))
}