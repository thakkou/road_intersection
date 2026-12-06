# Road Intersection Simulator

A Rust traffic-intersection simulation built with [Macroquad](https://macroquad.rs/). Vehicles are spawned from four directions, follow a random route, obey traffic lights, maintain safe spacing, and turn through the intersection.

## Features

- One-direction green-light traffic control
- Priority based on queued vehicles and waiting time
- Maximum green-light duration and clearance time
- Red-light stopping and safe leader-following distance
- Straight, left, and right vehicle routes
- Vehicle rotation during turning and exiting
- Keyboard spawning and Escape-key exit
- Shared configuration values in `config.rs`

## Controls

| Key | Action |
| --- | --- |
| Arrow Up | Spawn a vehicle heading South |
| Arrow Down | Spawn a vehicle heading North |
| Arrow Right | Spawn a vehicle heading West |
| Arrow Left | Spawn a vehicle heading East |
| R | Spawn a vehicle in a random direction |
| Escape | Close the simulation |

Vehicle spawning includes a cooldown and checks the distance of existing vehicles near the spawn edge.

## Vehicle Colors

| Route | Color |
| --- | --- |
| Straight | Blue |
| Left | Yellow |
| Right | Purple |

The route and color are assigned randomly when the vehicle is created. The vehicle follows that route until it leaves the screen.

## Requirements

- Rust with Cargo
- A Linux desktop environment supported by Macroquad

## Run

```bash
cargo run
```

## Test

```bash
cargo test
```

The unit tests cover the audit's lane-capacity calculation, green extension at capacity, safe-gap vehicle movement, and traffic-light exclusivity checks.

## Project Structure

```text
src/
├── main.rs          # Application entry point and frame-loop integration
├── config.rs        # Shared tunable values
├── spawning.rs      # Keyboard events, spawn cooldowns, and vehicle creation
├── road.rs          # Road geometry and road rendering
├── vehicles.rs      # Vehicle states, movement, turning, and rendering
├── priority.rs      # Approach queue and waiting-time priority calculation
└── traffic_light.rs # Traffic-light phases and green-direction selection
```

## Team Responsibilities

| Member | Responsibility | Primary files |
| --- | --- | --- |
| Taha | Events and spawning | `src/spawning.rs` |
| Oumayma | Display and Macroquad | `src/main.rs`, `src/road.rs`, `src/vehicles.rs`, `src/traffic_light.rs` |
| Logic member | Simulation rules | `src/vehicles.rs`, `src/priority.rs`, `src/traffic_light.rs` |

`src/config.rs` is shared by the whole team. Tunable values should be changed in one place instead of duplicated into module constants.

### Taha

Taha owns keyboard events and vehicle creation:

- Arrow-key direction selection
- Random-direction and random-route spawning
- Spawn cooldowns
- Minimum spawn spacing
- Escape-key shutdown

### Oumayma

Oumayma owns drawing and Macroquad usage:

- Window configuration
- Frame-loop drawing calls
- Road and lane rendering
- Traffic-light rendering
- Vehicle and windshield rendering

### Logic member

The logic member owns simulation behavior:

- Approaching, turning, and exiting states
- Straight and Bezier-turn movement
- Stop-line and red-light behavior
- Leader and safe-gap calculations
- Priority scoring
- Green-light selection and intersection clearance

## Shared Configuration

[src/config.rs](src/config.rs) contains:

- Window size
- Road and lane geometry
- Vehicle speed and dimensions
- Safe spacing
- Spawn cooldown and minimum distance
- Traffic-light timings
- Priority weights

Before changing shared values:

1. Notify the team.
2. Change the value in `src/config.rs` only.
3. Run `cargo fmt`.
4. Run `cargo test`.
5. Launch the application and test the affected behavior.

## Traffic-Light Behavior

Exactly one approach has a green light at a time. The controller:

1. Calculates the priority of each approach.
2. Keeps the current green while it remains useful.
3. Changes the green direction after the decision interval or maximum-green limit.
4. Starts a red-light clearance period before the next direction becomes green.
5. Waits for the intersection to empty before ending clearance.

## Development

```bash
cargo fmt
cargo test
cargo check
cargo run
```
