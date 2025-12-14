# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A Wayland desktop shell for Hyprland, built with GTK4 and gtk4-layer-shell. The project consists of:

- `desktop-shell`: GTK4-based UI for desktop shell components (status bar, etc.)
- `hyprland-ipc`: Custom IPC library for communicating with Hyprland compositor

## Development Commands

### Using Nix (Recommended)

Enter development environment (automatically loaded via direnv):

```bash
nix develop
```

Build the project:

```bash
nix build
```

Run the application:

```bash
nix run
```

### Using Cargo

Build the project:

```bash
cargo build
```

Run the application:

```bash
cargo run -p desktop-shell
```

### Runtime Requirements

The application requires these environment variables to communicate with Hyprland:

- `XDG_RUNTIME_DIR`: Runtime directory path
- `HYPRLAND_INSTANCE_SIGNATURE`: Hyprland instance identifier

## Build System

### Nix Flake Structure

The project uses a modular Nix flake with flake-parts:

- `nix/default.nix`: Main flake configuration
- `nix/crates.nix`: Cargo/Rust integration via nix-cargo-integration
- `nix/devshell.nix`: Development shell with pre-commit hooks
- `nix/packages.nix`: Package and app definitions

**Key Flake Inputs**:

- `nix-cargo-integration`: Integrates Cargo workspace with Nix builds
- `git-hooks-nix`: Pre-commit hooks (rustfmt, nixfmt-rfc-style, statix, commitizen, markdownlint)
- `flake-parts`: Modular flake structure

**Native Dependencies** (configured in `nix/crates.nix`):

- gtk4
- gtk4-layer-shell
- pkg-config

**Supported Systems**: x86_64-linux, aarch64-linux, x86_64-darwin, aarch64-darwin

### Cargo Workspace

Standard Cargo workspace with two crates in `crates/`:

- **desktop-shell**: Main application binary
- **hyprland-ipc**: Library for Hyprland IPC communication

Uses Rust edition 2024 with shared dependencies in root `Cargo.toml`.

## Architecture

### desktop-shell Architecture

The GTK4 application follows this initialization flow:

1. `main.rs` creates and runs the `Application`
2. `Application` (in `application.rs`) sets up:
   - GTK4 application with ID "dev.chesurah.shell"
   - Hyprland `EventManager` for IPC events
   - Signal handlers for application lifecycle
3. On activation, creates `StatusBar` and starts the event manager
4. `StatusBar` (in `ui/status_bar/mod.rs`):
   - Uses `gtk4-layer-shell` to create a top-anchored layer surface
   - Configured as exclusive zone on top edge of screen
   - Currently a skeleton implementation with placeholder label

### hyprland-ipc Architecture

Custom Hyprland IPC implementation with these components:

**Socket Management** (`sockets.rs`):

- Locates Hyprland sockets using `XDG_RUNTIME_DIR` and `HYPRLAND_INSTANCE_SIGNATURE` env vars
- Two socket types: Command (`.socket.sock`) and Event (`.socket2.sock`)

**Event System** (`events.rs`):

- Macro-based event definition system using `define_events!` and `parse_events!` macros
- Event types: `WorkspaceChanged`, `FullscreenChanged`, `WindowTitle`, `WindowTitle2`
- `EventManager`: Thread-safe pub/sub system for Hyprland events
  - Subscribe to specific event types with callbacks
  - Spawns background thread reading from event socket
  - Parses raw event strings into typed `Event` enum
  - Dispatches to registered callbacks via `Arc<Mutex<HashMap>>`

**Client** (`client.rs`):

- Skeleton for command socket communication (not yet implemented)

**Error Handling** (`types.rs`):

- Unified error type using `thiserror`
- Handles environment variable, IO, and JSON parsing errors

## Key Technologies

- **GTK4**: UI framework
- **gtk4-layer-shell**: Wayland layer-shell protocol for desktop shell surfaces
- **Unix sockets**: Direct communication with Hyprland compositor
- **Threading**: Background event processing with Arc/Mutex for shared state
- **Nix**: Reproducible builds and development environments
