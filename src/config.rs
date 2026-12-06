// Shared by the whole team: central place for every tunable value.
// All three members may update this file, and changes should be reviewed together.
// Change numbers here instead of hunting through the other modules.

// ---------------------------------------------------------------
// Window
// ---------------------------------------------------------------
pub const WINDOW_WIDTH: i32 = 1000;
pub const WINDOW_HEIGHT: i32 = 1000;

// ---------------------------------------------------------------
// Road geometry
// ---------------------------------------------------------------
pub const ROAD_WIDTH: f32 = 200.0;
pub const LANE_OFFSET: f32 = ROAD_WIDTH / 4.0;

// ---------------------------------------------------------------
// Vehicles
// ---------------------------------------------------------------
pub const SPEED: f32 = 150.0;
pub const VEHICLE_LENGTH: f32 = 38.0;
pub const HALF_LENGTH: f32 = VEHICLE_LENGTH / 2.0;
pub const SAFE_GAP: f32 = 30.0;
pub const TURN_CONTROL_DISTANCE: f32 = 70.0;

// ---------------------------------------------------------------
// Spawning
// ---------------------------------------------------------------
pub const SPAWN_COOLDOWN: f32 = 1.0;
pub const MIN_SPAWN_DISTANCE: f32 = VEHICLE_LENGTH + SAFE_GAP;

// ---------------------------------------------------------------
// Traffic lights & priority
// ---------------------------------------------------------------
/// Priorities are re-evaluated only on this interval so the light
/// cannot switch too fast. 5 seconds between decisions.
pub const GREEN_DECISION_INTERVAL: f32 = 5.0;

/// Safety cap: a green light is forced to change after this long, so a
/// busy road cannot keep the green (and starve the others).
pub const MAX_GREEN: f32 = 8.0;

/// Time during which every light is red so the intersection can empty.
pub const CLEARANCE: f32 = 0.8;

/// Distance of the traffic lights from the screen center.
pub const LIGHT_OFFSET: f32 = 115.0;

/// Weight of one queued vehicle in the priority score.
pub const PRIORITY_QUEUE_WEIGHT: f32 = 1.0;

/// Weight of the longest waiting time (in seconds) in the priority score.
pub const PRIORITY_WAIT_WEIGHT: f32 = 0.5;
