# Road Intersection Simulator

A Rust and Macroquad traffic-intersection simulation. Vehicles spawn from four directions, wait at traffic lights, and travel straight or turn through the intersection.

## Team Responsibilities

| Member | Area | Main files |
| --- | --- | --- |
| Taha | Events and spawning | `src/spawning.rs` |
| Oumayma | Display and Macroquad library usage | `src/main.rs`, `src/road.rs`, `src/traffic_light.rs`, vehicle rendering in `src/vehicles.rs` |
| Team member 3 | Traffic and vehicle logic | `src/vehicles.rs`, `src/priority.rs`, `src/traffic_light.rs` |

## Shared File

`src/config.rs` is shared by every member. It contains window, road, vehicle, spawning, traffic-light, and priority settings.

Before changing `config.rs`:

1. Tell the team which value will change.
2. Update the value in one place only.
3. Compile and test before pushing.
4. Avoid keeping duplicate constants in other source files.

## File Separation

### Taha: Events

`src/spawning.rs` owns:

- Keyboard input.
- Spawn key handling.
- Spawn cooldowns.
- Spawn-position safety checks.
- Creating new vehicles.

Taha should not implement road drawing or traffic-light state logic.

### Oumayma: Display and Macroquad

Oumayma owns the visual and library-facing code:

- Window configuration in `src/main.rs`.
- The render loop and clearing/drawing calls in `src/main.rs`.
- Road drawing in `src/road.rs`.
- Traffic-light drawing in `src/traffic_light.rs`.
- Vehicle drawing in `src/vehicles.rs`.
- Macroquad functions and types used to render the application.

Oumayma should not change traffic priority calculations or vehicle movement rules unless coordinating with the logic member.

### Logic member: Simulation Rules

The logic member owns:

- Vehicle states and movement in `src/vehicles.rs`.
- Route and turning decisions in `src/vehicles.rs`.
- Priority calculation in `src/priority.rs`.
- Traffic-light phase transitions and green-road selection in `src/traffic_light.rs`.
- Collision and spacing rules.

## Shared Integration

`src/main.rs` is the integration entry point. It initializes the simulator and calls each team module during the frame loop.

Do not move most implementation details into `main.rs`. It should coordinate:

- Event handling.
- Spawner updates.
- Traffic-controller updates.
- Vehicle updates.
- Rendering.

## Development Rules

- Keep every tunable value in `src/config.rs`.
- One responsibility per file where possible.
- Do not duplicate logic between modules.
- Create or update tests for behavior changes when possible.
- Pull before starting work to reduce merge conflicts.
- Before pushing: run `cargo fmt` and `cargo check`.

## Running the Project

```bash
cargo run
```

## Controls

| Key | Action |
| --- | --- |
| Arrow Up | Spawn vehicle heading South |
| Arrow Down | Spawn vehicle heading North |
| Arrow Right | Spawn vehicle heading West |
| Arrow Left | Spawn vehicle heading East |
| R | Spawn random vehicle |
| Escape | Quit |

## Vehicle Route Colors

| Route | Color |
| --- | --- |
| Straight | Blue |
| Left | Yellow |
| Right | Purple |

The route is assigned randomly when a vehicle is spawned. The vehicle keeps the same route and color until it leaves the screen.
