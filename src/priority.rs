// Logic: calculates approach priority from the current vehicle states.
use crate::config::{PRIORITY_QUEUE_WEIGHT, PRIORITY_WAIT_WEIGHT};
use crate::vehicles::{Direction, MovementState, Vehicle};

pub fn calc_priority(direction: Direction, vehicles: &[Vehicle]) -> f32 {
    let mut queued = 0.0;
    let mut longest_wait = 0.0f32;

    for vehicle in vehicles {
        // Only vehicles still driving towards the intersection belong to the queue.
        if vehicle.direction != direction || vehicle.state != MovementState::Approaching {
            continue;
        }

        queued += 1.0;
        longest_wait = longest_wait.max(vehicle.wait_time);
    }

    queued * PRIORITY_QUEUE_WEIGHT + longest_wait * PRIORITY_WAIT_WEIGHT
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::Route;

    #[test]
    fn priority_increases_with_queue_size() {
        let vehicles = vec![
            Vehicle::new(0.0, 100.0, Direction::North, Route::Straight),
            Vehicle::new(0.0, 150.0, Direction::North, Route::Right),
        ];

        let priority = calc_priority(Direction::North, &vehicles);

        assert_eq!(priority, 2.0 * PRIORITY_QUEUE_WEIGHT);
        assert_eq!(calc_priority(Direction::South, &vehicles), 0.0);
    }

    #[test]
    fn dynamic_congestion_priority_counts_capacity() {
        let vehicles = vec![
            Vehicle::new(0.0, 100.0, Direction::South, Route::Straight),
            Vehicle::new(0.0, 140.0, Direction::South, Route::Left),
            Vehicle::new(0.0, 180.0, Direction::South, Route::Right),
        ];

        assert_eq!(
            calc_priority(Direction::South, &vehicles),
            3.0 * PRIORITY_QUEUE_WEIGHT
        );
    }

    #[test]
    fn priority_includes_wait_time() {
        let mut vehicle = Vehicle::new(0.0, 100.0, Direction::East, Route::Left);
        vehicle.wait_time = 4.0;

        let priority = calc_priority(Direction::East, &[vehicle]);

        assert_eq!(priority, PRIORITY_QUEUE_WEIGHT + 4.0 * PRIORITY_WAIT_WEIGHT);
    }
}
