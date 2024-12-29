# Ratatuj in Orbit

This project is a terminal user interface (TUI) for the SpaceTraders.io API game, implemented using Rust and the
`ratatui` library for visualization.
It is part of the "Programming in Rust" course.
This project is not finished and probably will never be. It was created for learning purposes, and it is intended as a
demo.

## Features

- **Real-time updates**: The TUI updates in real-time to reflect the current state of the game.
- **Keyboard support**: Interact with the game using keyboard.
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
   Or you can run it with option with path to file where you have your token:
    ```sh
    cargo run --release -- file_with_token.txt
    ```

## Usage

- **Start the application**: Run the command `cargo run --release` to start the TUI.
- **Navigate the interface**: Use the arrow keys to navigate and interact with the game.
- **Quit the application**: Press `q` or at any point `ctrl + q` to quit the application.

### Working commands in console are:

- **Info**
- **Signup**
- **List**
    - **Agent**
    - **Waypoints**
    - **ShipYards**
- **Contracts**
    - **Show**
    - **Accept**
- **Ship**
    - **Search**

## Dependencies

- **Rust**: Ensure you have Rust installed. You can install it from [rust-lang.org](https://www.rust-lang.org/).
- **Cargo**: The Rust package manager.
- **ratatui**: A Rust library for building terminal user interfaces.
- and other libraries that are installed automatically via cargo...

## Acknowledgements

- [SpaceTraders.io](https://spacetraders.io/) for the API.
- [ratatui](https://github.com/ratatui/ratatui) for the TUI library.