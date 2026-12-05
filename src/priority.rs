use crate::config::{PRIORITY_QUEUE_WEIGHT, PRIORITY_WAIT_WEIGHT};
use crate::vehicles::{Direction, MovementState, Vehicle};

/// Priority score of one approach (one direction).
///
/// A road becomes more urgent when it has:
/// - more vehicles queued in front of the stop line, and
/// - at least one vehicle that has been stopped for a long time.
///
/// The traffic light controller compares the four scores and gives
/// the green to the road with the highest one.
 4*0.5 + 5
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
