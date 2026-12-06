// Logic - traffic phases and priority controller.
// Oumayma owns the draw_light and traffic-light drawing functions.
use crate::config::{CLEARANCE, GREEN_DECISION_INTERVAL, LIGHT_OFFSET, MAX_GREEN};
use crate::priority::calc_priority;
use crate::road::lane_capacity;
use crate::vehicles::{Direction, Vehicle};
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LightState {
    Red,
    Green,
}

/// What the controller is currently doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Exactly one direction is green.
    Green {
        direction: Direction,
        elapsed: f32,
        since_decision: f32,
    },
    /// All lights red while the box empties before `next` turns green.
    Clearance { next: Direction, elapsed: f32 },
}

/// Owns the traffic light phases.
///
/// Only one direction is green at a time ("one by one"). Every
/// `GREEN_DECISION_INTERVAL` seconds it calls `calc_priority()` for the
/// four approaches and gives the green to the most urgent road.
///
/// It also re-evaluates immediately (without waiting for the interval)
/// when the green road has no vehicles left, so a waiting road does not
/// sit at red for up to `GREEN_DECISION_INTERVAL` extra seconds.
pub struct TrafficController {
    phase: Phase,
}

impl TrafficController {
    pub fn new() -> Self {
        Self {
            phase: Phase::Green {
                direction: Direction::North,
                elapsed: 0.0,
                since_decision: 0.0,
            },
        }
    }

    pub fn update(&mut self, dt: f32, vehicles: &[Vehicle]) {
        let mut start_clearance: Option<Direction> = None;
        let mut start_green: Option<Direction> = None;

        match &mut self.phase {
            Phase::Green {
                direction,
                elapsed,
                since_decision,
            } => {
                *elapsed += dt;
                *since_decision += dt;

                let at_capacity = approach_at_capacity(*direction, vehicles);
                let any_approach_at_capacity = [
                    Direction::North,
                    Direction::South,
                    Direction::East,
                    Direction::West,
                ]
                .into_iter()
                .any(|approach| approach_at_capacity(approach, vehicles));
                let maxed_out = *elapsed >= MAX_GREEN;

                // The green road has served everyone: don't keep the others
                // waiting for the next tick, look for priority right away.
                let emptied = calc_priority(*direction, vehicles) <= 0.0;

                // Re-evaluate every decision interval, once the road has been
                // green for MAX_GREEN seconds, or as soon as it is empty.
                if *since_decision >= GREEN_DECISION_INTERVAL
                    || maxed_out
                    || emptied
                    || any_approach_at_capacity
                {
                    *since_decision = 0.0;

                    // Keep a full approach green until it has room for another vehicle.
                    if !at_capacity {
                        let exclude = if maxed_out || emptied {
                            Some(*direction)
                        } else {
                            None
                        };

                        if let Some(next) = best_direction(vehicles, exclude) {
                            if next != *direction {
                                start_clearance = Some(next);
                            }
                        }
                    }
                }
            }

            Phase::Clearance { next, elapsed } => {
                *elapsed += dt;

                let intersection_is_empty =
                    !vehicles.iter().any(|vehicle| vehicle.is_in_intersection());

                if *elapsed >= CLEARANCE && intersection_is_empty {
                    start_green = Some(*next);
                }
            }
        }

        if let Some(next) = start_clearance {
            self.phase = Phase::Clearance { next, elapsed: 0.0 };
        }

        if let Some(direction) = start_green {
            self.phase = Phase::Green {
                direction,
                elapsed: 0.0,
                since_decision: 0.0,
            };
        }
    }

    pub fn light_for(&self, direction: Direction) -> LightState {
        match self.phase {
            Phase::Green {
                direction: green, ..
            } if green == direction => LightState::Green,
            _ => LightState::Red,
        }
    }
}

fn approach_at_capacity(direction: Direction, vehicles: &[Vehicle]) -> bool {
    let queued = vehicles
        .iter()
        .filter(|vehicle| {
            vehicle.direction == direction
                && vehicle.state == crate::vehicles::MovementState::Approaching
        })
        .count();

    queued >= lane_capacity(direction)
}

/// Returns the approach with the highest priority, optionally ignoring one.
/// Empty approaches (priority 0) are skipped, so `None` means nobody is
/// waiting on the roads that were considered.
fn best_direction(vehicles: &[Vehicle], exclude: Option<Direction>) -> Option<Direction> {
    let mut best: Option<(Direction, f32)> = None;

    for direction in [
        Direction::North,
        Direction::South,
        Direction::East,
        Direction::West,
    ] {
        if Some(direction) == exclude {
            continue;
        }

        let priority = calc_priority(direction, vehicles);

        best = match best {
            Some((_, best_priority)) if best_priority >= priority => best,
            _ => Some((direction, priority)),
        };
    }

    best.filter(|(_, priority)| *priority > 0.0)
        .map(|(direction, _)| direction)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{GREEN_DECISION_INTERVAL, MAX_GREEN};
    use crate::vehicles::Route;

    #[test]
    fn only_selected_direction_is_green() {
        let mut controller = TrafficController::new();
        controller.phase = Phase::Green {
            direction: Direction::East,
            elapsed: 0.0,
            since_decision: 0.0,
        };

        assert_eq!(controller.light_for(Direction::East), LightState::Green);
        assert_eq!(controller.light_for(Direction::West), LightState::Red);
        assert_eq!(controller.light_for(Direction::North), LightState::Red);
        assert_eq!(controller.light_for(Direction::South), LightState::Red);
    }

    #[test]
    fn perpendicular_directions_cannot_be_green_together() {
        for direction in [
            Direction::North,
            Direction::South,
            Direction::East,
            Direction::West,
        ] {
            let controller = TrafficController {
                phase: Phase::Green {
                    direction,
                    elapsed: 0.0,
                    since_decision: 0.0,
                },
            };

            let green_count = [
                Direction::North,
                Direction::South,
                Direction::East,
                Direction::West,
            ]
            .iter()
            .filter(|&&candidate| controller.light_for(candidate) == LightState::Green)
            .count();

            assert_eq!(green_count, 1);
        }
    }

    #[test]
    fn full_green_approach_gets_an_extension() {
        let mut controller = TrafficController {
            phase: Phase::Green {
                direction: Direction::North,
                elapsed: MAX_GREEN,
                since_decision: GREEN_DECISION_INTERVAL,
            },
        };
        let north_capacity = lane_capacity(Direction::North);
        let mut vehicles = (0..north_capacity)
            .map(|_| Vehicle::new(0.0, 100.0, Direction::North, Route::Straight))
            .collect::<Vec<_>>();
        vehicles.push(Vehicle::new(0.0, 100.0, Direction::South, Route::Straight));

        controller.update(0.1, &vehicles);

        assert_eq!(controller.light_for(Direction::North), LightState::Green);
        assert_eq!(controller.light_for(Direction::South), LightState::Red);
    }
}

pub fn draw_light(x: f32, y: f32, state: LightState) {
    draw_rectangle(
        x - 10.0,
        y - 10.0,
        20.0,
        20.0,
        Color::from_rgba(25, 25, 25, 255),
    );

    let color = match state {
        LightState::Red => RED,
        LightState::Green => GREEN,
    };

    draw_circle(x, y, 6.0, color);
}

pub fn traffic_light_position(direction: Direction) -> (f32, f32) {
    let centre_x = screen_width() / 2.0;
    let centre_y = screen_height() / 2.0;

    match direction {
        Direction::North => (centre_x - LIGHT_OFFSET, centre_y - LIGHT_OFFSET),
        Direction::South => (centre_x + LIGHT_OFFSET, centre_y + LIGHT_OFFSET),
        Direction::West => (centre_x - LIGHT_OFFSET, centre_y + LIGHT_OFFSET),
        Direction::East => (centre_x + LIGHT_OFFSET, centre_y - LIGHT_OFFSET),
    }
}

pub fn draw_traffic_lights(controller: &TrafficController) {
    let approaches = [
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ];

    for direction in approaches {
        let (x, y) = traffic_light_position(direction);
        draw_light(x, y, controller.light_for(direction));
    }
}
