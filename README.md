<div align="center">

# `embedded-fsm`

**A lightweight, deterministic, allocation-free finite state machine for embedded systems.**

[![Rust 2024](https://img.shields.io/badge/Rust-2024-orange?logo=rust)](https://www.rust-lang.org/)
[![no_std](https://img.shields.io/badge/no__std-supported-success)](https://docs.rust-embedded.org/book/intro/no-std.html)

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

[![Documentation](https://docs.rs/embedded-fsm/badge.svg)](https://docs.rs/embedded-fsm)

</div>

---

`embedded-fsm` is a deterministic, allocation-free finite state machine (FSM) designed for resource-constrained embedded systems. It supports `no_std` environments, forbids `unsafe` code, and provides explicit transition error handling.

## ✨ Why embedded-fsm?

- **Lightweight:** minimal implementation suited to microcontrollers.
- **Deterministic:** explicit and reproducible state transitions.
- **Memory-efficient:** no heap allocations.
- **Safety-oriented:** forbids `unsafe` code.
- **Lifecycle hooks:** supports `on_enter`, `on_exit`, and `on_transition`.
- **Explicit error handling:** invalid transitions return a `TransitionError`.
- **Observable execution:** counts successful transitions and exposes the machine's current state.
- **Global transitions:** supports universal or emergency events via `global_step` from any state.

## 🔧 Features

- Explicit current-state management.
- Event-driven transitions through `dispatch` (one call performs at most one transition).
- Typed transition results using `Result`.
- Machine reset through `reset`.
- Current-state checks through `is_in_state`.
- Safe counting of successful transitions through `transition_count` (with `saturating_add` overflow protection).
- Lifecycle hooks when entering a state, leaving a state, and transitioning.
- Access to the underlying machine through `machine()` and `machine_mut()`.

## 📦 Installation

Add the dependency to your `Cargo.toml` file:

```toml
[dependencies]
embedded-fsm = "0.10"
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

    assert!(fsm.dispatch(Event::ButtonPressed).is_ok());

    assert_eq!(fsm.state(), State::Active);
    assert!(fsm.is_in_state(State::Active));
    assert_eq!(fsm.transition_count(), 1);
    assert_eq!(fsm.machine().activation_count, 1);

    // Invalid transitions are explicitly rejected.
    assert_eq!(
        fsm.dispatch(Event::ButtonPressed),
        Err(TransitionError::InvalidTransition)
    );
}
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
| `reset()` | Resets the FSM to its initial state. |

## 🎯 Design goals

- Ensure predictable state-transition behavior.
- Avoid all heap allocations.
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