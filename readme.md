# Ratatuj in Orbit

This project is a terminal user interface (TUI) for the SpaceTraders.io API game, implemented using Rust and the
`ratatui` library for visualization.
It is part of the "Programming in Rust" course.

## Features

- **Real-time updates**: The TUI updates in real-time to reflect the current state of the game.
- **Keyboard and mouse support**: Interact with the game using keyboard and mouse events.
- **Responsive design**: The interface adjusts to different terminal sizes.

## Installation

1. **Clone the repository**:
    ```sh
    git clone https://github.com/rcmarty/spacetraders-tui.git
    cd spacetraders-tui
    ```

2. **Build the project**:
    ```sh
    cargo build --release
    ```

3. **Run the project**:
    ```sh
    cargo run --release
    ```

## Usage

- **Start the application**: Run the command `cargo run --release` to start the TUI.
- **Navigate the interface**: Use the arrow keys to navigate and interact with the game.
- **Quit the application**: Press `q` to quit the application.

## Dependencies

- **Rust**: Ensure you have Rust installed. You can install it from [rust-lang.org](https://www.rust-lang.org/).
- **ratatui**: A Rust library for building terminal user interfaces.

## Acknowledgements

- [SpaceTraders.io](https://spacetraders.io/) for the API.
- [ratatui](https://github.com/ratatui/ratatui) for the TUI library.