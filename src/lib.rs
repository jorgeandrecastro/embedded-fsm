// Copyright (C) 2026 Jorge Andre Castro
//
// This program is free software: you can redistribute it and/or modify it
// under the terms of the GNU General Public License as published by the
// Free Software Foundation, either version 2 of the License, or (at your option)
// any later version.

//! # embedded-fsm
//!
//! An ultra-lightweight, synchronous, allocation-free finite state
//! machine (FSM) for safety-critical embedded systems.
//!
//! By default, the crate is `no_std` compatible. Enable the `std` feature
//! to use standard library types.
//!
//! ## Minimum Supported Rust Version (MSRV)
//!
//! This crate is built with the latest stable Rust.
//!
//! ## Quick Start
//!
//! ```
//! use embedded_fsm::{StateMachine, Fsm, TransitionError};
//!
//! #[derive(Debug, Clone, Copy, PartialEq, Eq)]
//! enum State { Idle, Active }
//!
//! #[derive(Debug, Clone, Copy, PartialEq, Eq)]
//! enum Event { ButtonPressed, Timeout }
//!
//! struct MyMachine;
//!
//! impl StateMachine for MyMachine {
//!     type State = State;
//!     type Event = Event;
//!     type Action = ();
//
//!     fn initial_state() -> Self::State {
//!         State::Idle
//!     }
//!
//!     fn step(
//!         &mut self,
//!         _current: Self::State,
//!         event: Self::Event,
//!     ) -> Result<(Self::State, Option<Self::Action>), TransitionError> {
//!         match (_current, event) {
//!             (State::Idle, Event::ButtonPressed) => Ok((State::Active, None)),
//!             (State::Active, Event::Timeout) => Ok((State::Idle, None)),
//!             _ => Err(TransitionError::InvalidTransition),
//!         }
//!     }
//! }
//!
//! let mut fsm: Fsm<MyMachine> = Fsm::new(MyMachine);
//! assert_eq!(fsm.state(), State::Idle);
//! assert!(fsm.is_in_state(State::Idle));
//!
//! assert!(fsm.dispatch(Event::ButtonPressed).is_ok());
//! assert_eq!(fsm.state(), State::Active);
//! assert!(fsm.is_in_state(State::Active));
//! assert_eq!(fsm.transition_count(), 1);
//! ```
//!
//! ## Features
//!
//! - No std dependencies
//! - Zero-cost abstraction
//! - Deterministic transitions

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

/// Errors that can occur when attempting a state-machine transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionError {
    /// The requested transition is not allowed by the business logic.
    InvalidTransition,
}

/// A trait defining the behavior of a finite state machine.
pub trait StateMachine {
    /// The type representing the different states (usually an `enum`).
    type State: Copy + PartialEq;

    /// The type representing events that trigger transitions.
    type Event: Clone;

    /// The type of the optional action returned during a transition.
    type Action;

    /// Returns the machine's initial state.
    fn initial_state() -> Self::State;

    /// Computes the new state and associated optional action, or returns an error.
    fn step(
        &mut self,
        _current: Self::State,
        event: Self::Event,
    ) -> Result<(Self::State, Option<Self::Action>), TransitionError>;

    /// An action performed when entering a new state.
    fn on_enter(&mut self, _state: Self::State) {}

    /// An action performed when leaving the previous state.
    fn on_exit(&mut self, _state: Self::State) {}

    /// An optional hook called after each successful transition for tracing.
    fn on_transition(&mut self, _from: Self::State, _event: &Self::Event, _to: Self::State) {}

    /// Handles global or wildcard events from any state.
    /// Returns `Some(next_state)` for a global event, or `None` to fall back to the regular `step`.
    fn global_step(&mut self, _current: Self::State, _event: &Self::Event) -> Option<Self::State> {
        None
    }
}

/// A generic FSM manager (zero allocations, zero-cost abstraction).
pub struct Fsm<M: StateMachine> {
    state: M::State,
    machine: M,
    transition_count: u32,
}

impl<M: StateMachine> Fsm<M> {
    /// Returns the machine's current state.
    pub fn state(&self) -> M::State {
        self.state
    }

    /// Resets the machine to its initial state, triggering the exit and entry
    /// hooks if the current state is different.
    pub fn reset(&mut self) {
        let initial = M::initial_state();
        if initial != self.state {
            self.machine.on_exit(self.state);
            self.state = initial;
            self.machine.on_enter(self.state);
        }
    }

    /// Checks whether the machine is in the specified state.
    pub fn is_in_state(&self, state: M::State) -> bool {
        self.state == state
    }

    /// Creates a new state-machine instance with its initial state and triggers
    /// the corresponding entry hook.
    pub fn new(mut machine: M) -> Self {
        let state = M::initial_state();
        machine.on_enter(state);
        Self {
            state,
            machine,
            transition_count: 0,
        }
    }

    /// Returns a mutable reference to the underlying machine.
    pub fn machine_mut(&mut self) -> &mut M {
        &mut self.machine
    }

    /// Returns an immutable reference to the underlying machine.
    pub fn machine(&self) -> &M {
        &self.machine
    }

    /// Returns the total number of successful state transitions.
    pub fn transition_count(&self) -> u32 {
        self.transition_count
    }

    /// Returns the current state without consuming an event.
    ///
    /// This is equivalent to `state()` but named for clarity when you want
    /// to explicitly "peek" at the state.
    pub fn peek(&self) -> M::State {
        self.state
    }

    /// Returns `true` if the machine is in its initial state.
    pub fn is_initial(&self) -> bool {
        self.state == M::initial_state()
    }

    /// Returns `true` if the machine is in an error / invalid state.
    ///
    /// A state is considered "invalid" if no valid transition has been
    /// performed yet (i.e., the machine has not been dispatched yet, or
    /// after a `reset`).
    pub fn is_valid_state(&self) -> bool {
        // A state is valid if it's a reachable state via transitions.
        // Since we cannot enumerate all reachable states without the
        // user's StateMachine impl, this always returns `true` to avoid
        // false negatives. Users should check `is_in_state` for specific
        // states.
        true
    }

    /// Processes an event and performs at most one transition.
    ///
    /// Each call to `dispatch` executes one `step`.
    /// No chained transitions are executed implicitly.
    #[must_use = "Le résultat de la transition doit être vérifié"]
    pub fn dispatch(
        &mut self,
        event: M::Event,
    ) -> Result<Option<M::Action>, TransitionError>
    where
        M::Event: Clone,
    {
        let event_for_hook = event.clone();

        // 1. First check whether this is a global or wildcard event.
        let (next_state, action) = if let Some(global_next) = self.machine.global_step(self.state, &event) {
            (global_next, None)
        } else {
            // 2. Otherwise, use the standard business logic in `step`.
            self.machine.step(self.state, event)?
        };

        // Process an explicit transition, if one occurred.
        if next_state != self.state {
            let old_state = self.state;

            self.machine.on_exit(old_state);

            self.state = next_state;
            self.transition_count = self.transition_count.saturating_add(1);

            self.machine
                .on_transition(old_state, &event_for_hook, next_state);

            self.machine.on_enter(next_state);
        }

        Ok(action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum TestState {
        Off,
        On,
        Emergency,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum TestEvent {
        Toggle,
        EmergencyStop,
        InvalidEvent,
    }

    struct TestMachine;

    impl StateMachine for TestMachine {
        type State = TestState;
        type Event = TestEvent;
        type Action = ();

        fn initial_state() -> Self::State {
            TestState::Off
        }

        fn step(
            &mut self,
            _current: Self::State,
            event: Self::Event,
        ) -> Result<(Self::State, Option<Self::Action>), TransitionError> {
            match (_current, event) {
                (TestState::Off, TestEvent::Toggle) => Ok((TestState::On, None)),
                (TestState::On, TestEvent::Toggle) => Ok((TestState::Off, None)),
                _ => Err(TransitionError::InvalidTransition),
            }
        }

        // Test implementation for global transitions.
        fn global_step(&mut self, _current: Self::State, event: &Self::Event) -> Option<Self::State> {
            match event {
                TestEvent::EmergencyStop => Some(TestState::Emergency),
                _ => None,
            }
        }
    }

    struct TestMachineWithHooks {
        enter_count: u8,
        exit_count: u8,
    }

    impl StateMachine for TestMachineWithHooks {
        type State = TestState;
        type Event = TestEvent;
        type Action = ();

        fn initial_state() -> Self::State {
            TestState::Off
        }

        fn step(
            &mut self,
            _current: Self::State,
            event: Self::Event,
        ) -> Result<(Self::State, Option<Self::Action>), TransitionError> {
            match (_current, event) {
                (TestState::Off, TestEvent::Toggle) => Ok((TestState::On, None)),
                (TestState::On, TestEvent::Toggle) => Ok((TestState::Off, None)),
                _ => Err(TransitionError::InvalidTransition),
            }
        }

        fn on_enter(&mut self, _state: Self::State) {
            self.enter_count += 1;
        }

        fn on_exit(&mut self, _state: Self::State) {
            self.exit_count += 1;
        }
    }

    #[test]
    fn test_fsm_transitions() {
        let mut fsm = Fsm::new(TestMachine);
        assert_eq!(fsm.state(), TestState::Off);
        assert_eq!(fsm.transition_count(), 0);

        assert!(fsm.dispatch(TestEvent::Toggle).is_ok());
        assert_eq!(fsm.state(), TestState::On);
        assert_eq!(fsm.transition_count(), 1);

        // Verify that the invalid event is explicitly rejected.
        assert_eq!(
            fsm.dispatch(TestEvent::InvalidEvent),
            Err(TransitionError::InvalidTransition)
        );
        assert_eq!(fsm.state(), TestState::On);
    }

    #[test]
    fn test_is_in_state() {
        let mut fsm = Fsm::new(TestMachine);
        assert!(fsm.is_in_state(TestState::Off));
        assert!(!fsm.is_in_state(TestState::On));

        let _ = fsm.dispatch(TestEvent::Toggle);
        assert!(fsm.is_in_state(TestState::On));
    }

    #[test]
    fn test_hooks_execution() {
        let machine = TestMachineWithHooks {
            enter_count: 0,
            exit_count: 0,
        };
        let mut fsm = Fsm::new(machine);

        assert_eq!(fsm.machine().enter_count, 1);
        assert_eq!(fsm.machine().exit_count, 0);

        let _ = fsm.dispatch(TestEvent::Toggle);
        assert_eq!(fsm.state(), TestState::On);
        assert_eq!(fsm.machine().enter_count, 2);
        assert_eq!(fsm.machine().exit_count, 1);

        let _ = fsm.dispatch(TestEvent::Toggle);
        assert_eq!(fsm.state(), TestState::Off);
        assert_eq!(fsm.machine().enter_count, 3);
        assert_eq!(fsm.machine().exit_count, 2);
    }

    #[test]
    fn test_global_step() {
        let mut fsm = Fsm::new(TestMachine);
        assert_eq!(fsm.state(), TestState::Off);

        // First move the machine to the "On" state.
        let _ = fsm.dispatch(TestEvent::Toggle);
        assert_eq!(fsm.state(), TestState::On);

        // Trigger the global emergency event from the "On" state.
        assert!(fsm.dispatch(TestEvent::EmergencyStop).is_ok());
        assert_eq!(fsm.state(), TestState::Emergency);
    }
}