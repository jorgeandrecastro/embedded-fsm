<div align="center">

# `embedded-fsm`

**A lightweight, deterministic, allocation-free finite state machine for embedded systems.**

[![Rust 2024](https://img.shields.io/badge/Rust-2024-orange?logo=rust)](https://www.rust-lang.org/)
[![no_std](https://img.shields.io/badge/no__std-supported-success)](https://docs.rust-embedded.org/book/intro/no-std.html)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)
[![Documentation](https://docs.rs/embedded-fsm/badge.svg)](https://docs.rs/embedded-fsm)

</div>

---

`embedded-fsm` is a deterministic, allocation-free finite state machine (FSM) designed for resource-constrained embedded systems. It supports `no_std` environments (default), forbids `unsafe` code, and provides explicit transition error handling.

## ✨ Why embedded-fsm?

- **Lightweight:** minimal implementation suited to microcontrollers.
- **Deterministic:** explicit and reproducible state transitions.
- **Memory-efficient:** no heap allocations (default `no_std`).
- **Safety-oriented:** forbids `unsafe` code.
- **Lifecycle hooks:** supports `on_enter`, `on_exit`, and `on_transition`.
- **Explicit error handling:** invalid transitions return a `TransitionError`.
- **Observable execution:** counts successful transitions and exposes the machine's current state.
- **Global transitions:** supports universal or emergency events via `global_step` from any state.
- **State inspection:** `peek()`, `is_initial()`, `is_valid_state()` methods.
- **Serde support:** optional `serde` feature for JSON serialization/deserialization.

## 🔧 Features

- Explicit current-state management.
- Event-driven transitions through `dispatch` (one call performs at most one transition).
- Typed transition results using `Result`.
- Machine reset through `reset`.
- Current-state checks through `is_in_state`.
- Safe counting of successful transitions through `transition_count` (with `saturating_add` overflow protection).
- Lifecycle hooks when entering a state, leaving a state, and transitioning.
- Access to the underlying machine through `machine()` and `machine_mut()`.
- **State inspection:** `peek()`, `is_initial()`, `is_valid_state()`.
- **Serde support:** optional `serde` feature for JSON serialization/deserialization.

## 📦 Installation

Add the dependency to your `Cargo.toml` file:

```toml
# Default: no_std, minimal footprint
embedded-fsm = "0.11"

# Optional: enable std support
# embedded-fsm = { version = "0.11", features = ["std"] }

# Optional: enable serde serialization
# embedded-fsm = { version = "0.11", features = ["serde"] }
```

## 🚀 Quick start

```rust
use embedded_fsm::{Fsm, StateMachine, TransitionError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Idle,
    Active,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    ButtonPressed,
    Timeout,
}

struct MyMachine {
    activation_count: u32,
}

impl StateMachine for MyMachine {
    type State = State;
    type Event = Event;
    type Action = ();

    fn initial_state() -> Self::State {
        State::Idle
    }

    fn step(
        &mut self,
        current: Self::State,
        event: Self::Event,
    ) -> Result<(Self::State, Option<Self::Action>), TransitionError> {
        match (current, event) {
            (State::Idle, Event::ButtonPressed) => {
                self.activation_count += 1;
                Ok((State::Active, None))
            }
            (State::Active, Event::Timeout) => {
                Ok((State::Idle, None))
            }
            _ => Err(TransitionError::InvalidTransition),
        }
    }
}

fn main() {
    let machine = MyMachine {
        activation_count: 0,
    };

    let mut fsm = Fsm::new(machine);

    assert_eq!(fsm.state(), State::Idle);
    assert_eq!(fsm.transition_count(), 0);
    assert!(fsm.is_initial());

    assert!(fsm.dispatch(Event::ButtonPressed).is_ok());
    assert_eq!(fsm.state(), State::Active);
    assert!(fsm.is_in_state(State::Active));
    assert!(fsm.peek() == State::Active);       // New: peek at state
    assert_eq!(fsm.transition_count(), 1);

    // Reset to initial state
    fsm.reset();
    assert!(fsm.is_initial());

    // Invalid transitions are explicitly rejected.
    assert_eq!(
        fsm.dispatch(Event::ButtonPressed),
        Err(TransitionError::InvalidTransition)
    );
}
```

## 🚀 Quick start with serde

```rust
# #[cfg(feature = "serde")]
# {
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
enum State { Idle, Active }
#[derive(Debug, Serialize, Deserialize)]
enum Event { ButtonPressed, Timeout }

struct MyMachine;
impl StateMachine for MyMachine {
    type State = State;
    type Event = Event;
    type Action = ();
    fn initial_state() -> Self::State { State::Idle }
    fn step(&mut self, _: Self::State, _: Self::Event) -> Result<(Self::State, Option<Self::Action>), TransitionError> { unimplemented!() }
}

// Serialize/deserialize the FSM state:
let fsm = embedded_fsm::Fsm::<MyMachine>::new(MyMachine);
let bytes = serde_json::to_string(&fsm).unwrap();
let fsm2: embedded_fsm::Fsm<MyMachine> = serde_json::from_str(&bytes).unwrap();
# }
```

## 🧩 Architecture

The library separates a state machine's transition logic from its runtime engine.

### `StateMachine`

Defines the machine's behavior:

- `initial_state()` defines the initial state.
- `step()` evaluates an event and determines the next state.
- `on_enter`, `on_exit`, and `on_transition` provide optional lifecycle hooks.
- `global_step()` intercepts global events from any state (optional).

### `Fsm`

Manages execution and exposes the following operations:

| Method | Description |
| --- | --- |
| `dispatch(event)` | Processes an event and returns the transition result. |
| `state()` | Returns the current state. |
| `is_in_state(state)` | Checks whether the machine is in a given state. |
| `transition_count()` | Returns the number of successful transitions. |
| `machine()` | Provides read-only access to the underlying machine. |
| `machine_mut()` | Provides mutable access to the underlying machine. |
| `peek()` | Returns the current state without consuming an event. |
| `is_initial()` | Checks if the machine is in its initial state. |
| `is_valid_state()` | Checks if the machine is in a valid state. |
| `reset()` | Resets the FSM to its initial state. |

## 🎯 Design goals

- Ensure predictable state-transition behavior.
- Avoid all heap allocations (default: `no_std`).
- Support `no_std` environments.
- Handle invalid transitions explicitly.
- Minimize runtime overhead for embedded applications.

> **Scope:** These design properties support the development of embedded
> systems subject to safety requirements. However, they do not by themselves
> demonstrate compliance with any ISO standard or certify the system for
> safety-critical use.

## 📚 Documentation and source code

- [API documentation](https://docs.rs/embedded-fsm)
- [GitHub repository](https://github.com/jorgeandrecastro/embedded-fsm)
- [The Embedded Rust Book](https://docs.rust-embedded.org/book/)

## 📝 Changelog

For a detailed history of all changes, see the [CHANGELOG.md](CHANGELOG.md) file.

## 🛡️ License

Licensed under either of:

    MIT license (http://opensource.org/licenses/MIT)

    Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)

at your option.

## 🦅 About

Developed by Jorge Andre Castro.