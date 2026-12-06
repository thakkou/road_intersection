// Logic: vehicle state and movement.
// Oumayma owns the rendering and Macroquad drawing code in this module.
use macroquad::prelude::*;

// use crate::road::stop_line_position;
// use crate::traffic_light::LightState;

use crate::config::{
    HALF_LENGTH, LANE_OFFSET, ROAD_WIDTH, SAFE_GAP, SPEED, TURN_CONTROL_DISTANCE, VEHICLE_LENGTH,
};
use crate::road::stop_line_position;
use crate::traffic_light::LightState;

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
    pub wait_time: f32,

    pub path: Option<[Vec2; 4]>,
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
            wait_time: 0.0,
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

    // Calculate the direction after completing the selected route.
    fn exit_direction(&self) -> Vec2 {
        let incoming = self.initial_direction();

        match self.route {
            Route::Straight => incoming,
            Route::Left => vec2(incoming.y, -incoming.x),
            Route::Right => vec2(-incoming.y, incoming.x),
        }
    }

    fn move_towards(current: Vec2, target: Vec2, max_distance: f32) -> Vec2 {
        let difference = target - current;
        let distance = difference.length();

        if distance <= max_distance || distance == 0.0 {
            target
        } else {
            current + difference / distance * max_distance
        }
    }

    pub fn update(&mut self, dt: f32, light: LightState, leader_s: Option<f32>) {
        match self.state {
            MovementState::Approaching => {
                self.approach(dt, light, leader_s);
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

    pub fn is_in_intersection(&self) -> bool {
        if self.state == MovementState::Turning {
            return true;
        }

        let center_x = screen_width() / 2.0;
        let center_y = screen_height() / 2.0;
        let boundary = ROAD_WIDTH / 2.0 + HALF_LENGTH;

        (self.x - center_x).abs() < boundary && (self.y - center_y).abs() < boundary
    }

    // Position of this vehicle along its incoming axis (grows towards the intersection).
    fn axis_position(&self) -> f32 {
        vec2(self.x, self.y).dot(self.initial_direction())
    }

    // Axis position of the closest vehicle ahead in the same lane that is still approaching.
    pub fn leader_position(&self, others: &[Vehicle]) -> Option<f32> {
        let mine = self.axis_position();

        others
            .iter()
            .filter(|o| o.direction == self.direction && o.state == MovementState::Approaching)
            .map(|o| o.axis_position())
            .filter(|&s| s > mine)
            .fold(None, |best: Option<f32>, s| match best {
                Some(b) if b <= s => Some(b),
                _ => Some(s),
            })
    }

    pub fn next_axis_position(current_s: f32, stop_s: f32, leader_s: Option<f32>, dt: f32) -> f32 {
        let mut limit_s = stop_s;

        if let Some(leader) = leader_s {
            limit_s = limit_s.min(leader - VEHICLE_LENGTH - SAFE_GAP);
        }

        (current_s + SPEED * dt).min(limit_s).max(current_s)
    }

    fn approach(&mut self, dt: f32, light: LightState, leader_s: Option<f32>) {
        let incoming = self.initial_direction();

        let (stop_x, stop_y) = stop_line_position(self.direction);

        // Vehicle center position when its front reaches the stop line.
        let stop_position = vec2(stop_x, stop_y) - incoming * HALF_LENGTH;
        let stop_s = stop_position.dot(incoming);

        // Furthest point we may drive to: the stop line, or behind the car in front.
        let current_s = self.axis_position();
        let new_s = Self::next_axis_position(current_s, stop_s, leader_s, dt);
        let delta = new_s - current_s;

        self.x += incoming.x * delta;
        self.y += incoming.y * delta;

        if delta.abs() <= 0.01 {
            self.wait_time += dt;
        } else {
            self.wait_time = 0.0;
        }

        // Not at the stop line yet (still driving, or queued behind another car).
        if (stop_s - new_s).abs() > 0.01 {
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
        let position = bezier_point(path, t);

        self.x = position.x;
        self.y = position.y;

        // Calculate orientation from the curve's tangent.
        let tangent = bezier_tangent(path, t);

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
        let width = 38.0;
        let height = 22.0;
        let angle = self.heading.y.atan2(self.heading.x);

        draw_rectangle_ex(
            self.x,
            self.y,
            width,
            height,
            DrawRectangleParams {
                offset: vec2(0.5, 0.5),
                rotation: angle,
                color: self.color(),
            },
        );

        let windshield_center = vec2(self.x, self.y) + self.heading * 7.0;

        draw_rectangle_ex(
            windshield_center.x,
            windshield_center.y,
            14.0,
            10.0,
            DrawRectangleParams {
                offset: vec2(0.5, 0.5),
                rotation: angle,
                color: Color::from_rgba(35, 35, 45, 255),
            },
        );
    }

    fn start_turn(&mut self) {
        let p0 = vec2(self.x, self.y);

        let incoming = self.initial_direction();
        let outgoing = self.exit_direction();

        let center = vec2(screen_width() / 2.0, screen_height() / 2.0);

        // Right-hand side of the outgoing lane.
        let right = vec2(-outgoing.y, outgoing.x);

        // Position beyond the intersection boundary.
        let p3 = center + outgoing * (ROAD_WIDTH / 2.0 + HALF_LENGTH) + right * LANE_OFFSET;

        // Control points determine the entry and exit tangents.
        let p1 = p0 + incoming * TURN_CONTROL_DISTANCE;
        let p2 = p3 - outgoing * TURN_CONTROL_DISTANCE;

        let path = [p0, p1, p2, p3];

        // Approximate curve length.
        let mut length = 0.0;
        let mut previous = p0;

        for i in 1..=50 {
            let t = i as f32 / 50.0;
            let current = bezier_point(path, t);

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

    p0 * u.powi(3) + p1 * (3.0 * u.powi(2) * t) + p2 * (3.0 * u * t.powi(2)) + p3 * t.powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicle_stops_before_safe_gap() {
        let next = Vehicle::next_axis_position(200.0, 300.0, Some(290.0), 1.0);

        assert_eq!(next, 290.0 - VEHICLE_LENGTH - SAFE_GAP);
    }

    #[test]
    fn vehicle_moves_without_leader_up_to_stop_line() {
        let next = Vehicle::next_axis_position(250.0, 300.0, None, 0.2);

        assert_eq!(next, 280.0);
    }
}

fn bezier_tangent(path: [Vec2; 4], t: f32) -> Vec2 {
    let [p0, p1, p2, p3] = path;

    let u = 1.0 - t;

    (p1 - p0) * (3.0 * u.powi(2)) + (p2 - p1) * (6.0 * u * t) + (p3 - p2) * (3.0 * t.powi(2))
}
