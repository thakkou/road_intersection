# Road Intersection Simulator

A small traffic-intersection simulation written in Rust with
[macroquad](https://macroquad.rs/). Cars drive up to a stop line, obey the
traffic lights, and either go straight or follow a curve to turn.

## Project structure

```
road_intersection/
├── Cargo.toml
└── src/
    ├── main.rs            # entry point + the game loop
    ├── config.rs          # all tunable values in one place
    ├── road.rs            # map geometry (lanes, stop lines, drawing)
    ├── vehicles.rs        # Vehicle struct: movement, turning, rendering
    ├── spawning.rs        # keyboard input + safe vehicle spawning
    ├── priority.rs        # calc_priority(): ranks a road by urgency
    └── traffic_light.rs   # TrafficController: phases + light drawing
```

## What changed in this update

### 1. New `config.rs` — all settings in one file
Every tunable number now lives in `src/config.rs` instead of being scattered
across the modules: window size, road width, lane offset, car speed, safe gap,
spawn cooldown, light timings, and the priority weights. To tweak the
simulation, change values there.

### 2. New `priority.rs` — `calc_priority()`
Each road (direction) gets a priority score every time the controller makes a
decision. The score is based on:

- **Queue size** — how many vehicles are still approaching the stop line in
  that lane.
- **Time stopped** — the longest time any of those vehicles has been standing
  still (waiting at a red light or queued behind another car).

```
priority = queued_vehicles * PRIORITY_QUEUE_WEIGHT
         + longest_wait_seconds * PRIORITY_WAIT_WEIGHT
```

The weights are in `config.rs`, so you can make one factor count more than the
other.

### 3. `traffic_light.rs` — one green at a time
The old logic gave green to **two** directions at once (North + South, then
East + West). It now gives green to **exactly one direction at a time**, chosen
by highest priority.

The controller is a small state machine:

- `Green(direction)` — one road is green.
- `Clearance(next)` — all lights red for `CLEARANCE` seconds so the
  intersection empties before the next road turns green.

**Decision timing:** priorities are re-evaluated every
`GREEN_DECISION_INTERVAL` seconds (5s by default). This prevents fast,
twitchy switching. If the current road still has the highest priority it keeps
its green; otherwise the controller starts a clearance and switches.

**Early hand-over:** the interval is not waited out when the green road has no
vehicles left. As soon as the last car leaves its queue, the controller
re-runs `calc_priority()` immediately and passes the green to the road that is
waiting (after the normal clearance). Empty approaches are skipped, so if
nobody is waiting the current road simply stays green.

A `MAX_GREEN` cap (8s) forces a change even on a busy road so it cannot starve
the other approaches. The cap acts immediately (it does not wait for the next
decision tick): once a direction has been green that long, it is excluded from
the candidates and the next road takes over after the clearance.

### 4. `vehicles.rs` — stop-time tracking
Each `Vehicle` now has a `wait_time` field. It grows while the car is not
moving (red light or stuck in a queue) and resets when it moves again.
`priority.rs` reads this value.

### 5. `main.rs` — simplified loop
The old `timer`, `duration`, `north_south_green` and `all_red` variables are
gone. A single `TrafficController` is created at startup, updated each frame,
and asked `light_for(direction)` when updating each vehicle. Drawing uses
`draw_traffic_lights(&controller)`.

## Controls

| Key        | Action                          |
|------------|---------------------------------|
| `Up`       | Spawn a car heading South       |
| `Down`     | Spawn a car heading North       |
| `Right`    | Spawn a car heading West        |
| `Left`     | Spawn a car heading East        |
| `R`        | Spawn a random-direction car    |
| `Esc`      | Quit                            |

Car colors show the chosen route: blue = straight, yellow = left, purple = right.

## Running

```bash
cargo run
```

Built with Rust edition 2024 and `macroquad = "0.4.16"`.
