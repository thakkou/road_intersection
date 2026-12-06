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
