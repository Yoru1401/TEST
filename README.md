# Bevy Playground

A 3D character controller and physics sandbox built using the [Bevy Game Engine](https://bevyengine.org/) (v0.18). It features a custom kinematic character controller integrated with Avian 3D physics, a third-person collision-aware camera, a robust input management system, and an interactive UI.

---

## 🚀 Quick Start

Ensure you have the Rust toolchain installed. Then, clone the repository and run:

```bash
# Run in development mode
cargo run

# Run with optimization (recommended for smooth physics simulation)
cargo run --release
```

---

## 🛠️ Key Features & Architecture

The project is structured under the `game` module and consists of the following systems:

### 1. Kinematic Character Controller (`src/game/physics`)
Instead of relying on the default rigid-body dynamic physics for character movement, this project implements a custom **kinematic character controller** on top of **Avian 3D** (`avian3d = "0.6"`):
- **Manual Integration**: Utilizes the `CustomPositionIntegration` marker component from `avian3d` to bypass default position solvers, allowing full control over the player's movement and position updates.
- **Move-and-Slide**: Implements custom collision resolution (`resolve_collisions`) with multi-iteration shape-casting, sliding along collision plane tangents, and minor skin-width (`SKIN_WIDTH = 0.01`) offsets to avoid stuck states.
- **Environment Interaction**:
  - **Ground Detection**: Casts a sphere downward (`detect_ground`) to determine if the player is grounded and retrieves the slope normal.
  - **Wall Jumps**: Checks active contacts when not grounded to allow players to jump/kick off walls.
  - **Spring & Tension Forces**: Supports anchoring entities using elastic spring hooks (`SpringAnchor`) and gravity-compensating ropes/anchors (`TensionAnchor`).

### 2. Collision-Aware Camera (`src/game/camera`)
A third-person orbital camera follows the player with smooth pitch and yaw rotations:
- **Clipping Prevention**: Uses a spatial sphere cast (`spatial_query.cast_shape`) from the player towards the desired camera position. If a wall or obstacle is detected, the camera zooms in smoothly to prevent clipping inside geometry.
- **Sensitivity & Constraints**: Constrains vertical looking (pitch) to prevent camera flips and features adjustable sensitivity for mouse/joystick movement.

### 3. State Management (`src/game/states`)
The game is managed via three core states:
- `MainMenu`: Displays the game title and an option to start.
- `Playing`: The active sandbox world where the player can move around.
- `Paused`: Pauses the game, darkens the viewport, and overlays a menu with "Resume" and "Quit" options.

### 4. Input Mapping (`src/game/input`)
Powered by `leafwing-input-manager`, inputs are fully mapped to both keyboard/mouse and gamepads:

| Action | Keyboard / Mouse | Gamepad |
| :--- | :--- | :--- |
| **Move** | `W` / `A` / `S` / `D` | Left Joystick |
| **Jump** | `Space` | South Button (A / Cross) |
| **Look** | Mouse Movement | Right Joystick (Inverted Y) |
| **Pause** | `Escape` or `P` | Start Button |

### 5. UI System (`src/game/ui`)
The UI is constructed using `univis_ui`, a flexible UI layout framework for Bevy:
- Fully declarative tree structure with custom layout elements (`UNode`, `ULayout`).
- Interactive buttons (`MenuButton`) with custom hover, pressed, and normal state color palettes.
- Listens to system cursor pointers using event observers (`Pointer<Click>`).

### 6. Sandbox Level Design (`src/game/setup`)
The level contains several zones designed to test the character controller:
- **Zone A (Stairs)**: A series of steps with increasing height to test step-climbing.
- **Zone B (Ramps)**: Ramps rotated at varying angles to test physics sliding and slope limits.
- **Zone C (Wall)**: A giant vertical wall designed for testing camera collisions and wall jumping.

---

## 📂 Project Structure

```text
src/
├── lib.rs            # Top-level module declarations
├── main.rs           # Application entrypoint
├── prelude.rs        # Global re-exports (Bevy, Avian3d, Leafwing, Univis UI)
└── game/             # Main game module
    ├── mod.rs        # Re-exports for submodules
    ├── plugin.rs     # Primary GamePlugin registration
    ├── states.rs     # GameState declarations
    ├── camera/       # Orbit camera plugins and systems
    ├── input/        # Action declarations and input bindings
    ├── physics/      # Move-and-slide resolver and forces systems
    ├── player/       # Player components and controller systems
    ├── setup/        # Spawn logic for lighting, player, and terrain
    └── ui/           # Main menu and pause menu screens
```

---

## 🧩 Dependencies

The core configuration is defined in [Cargo.toml](file:///c:/Users/Flori/Desktop/TEST/Cargo.toml):
- **`bevy`**: Underlying game engine.
- **`avian3d`**: 3D physics collision backend and queries.
- **`univis_ui`**: Responsive UI widget styling and rendering.
- **`leafwing-input-manager`**: Multi-input binding and action state processing.
