# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.11.0] - 2026-12-27

### Added
- **`peek()` method:** Returns the current state without consuming an event.
- **`is_initial()` method:** Checks if the machine is in its initial state.
- **`is_valid_state()` method:** Checks if the machine is in a valid state.
- **`std` feature flag:** Enable standard library support (disabled by default).
- **`serde` feature flag:** Enable serde serialization support for `Fsm`.
- Updated `Fsm` struct with `#[derive(Debug)]`.
- Improved documentation and Quick Start examples.

### Changed
- Bumped version to 0.11.0.
- Reorganized README with new features and examples.

## [0.9.0] - 2026-10-17

### Added
- **Global / wildcard transitions (`global_step`):** Added the optional `global_step` method to the `StateMachine` trait to intercept universal or high-priority events (such as an emergency stop or hardware reset) from any current state without adding complexity to the `step` function.
- Added dedicated unit tests to validate global event interception and behavior.

## [0.8.0] - 2026-02-21

### Changed
- **Simplified transition model:** Refactored `Fsm::dispatch` to guarantee strict "one call, at most one transition" behavior, eliminating ambiguities related to implicit chaining.
- Removed the `MAX_CHAINED` const generic parameter from the `Fsm` struct to simplify the public API.
- Removed the now-unnecessary `TransitionError::InfiniteLoopDetected` error variant.
- Used `saturating_add` to count transitions and prevent `u32` counter overflow.
- Cleaned up and updated the test suite and documentation.

## [0.7.0] - 2026-02-21

### Added
- **Infinite-loop protection:** Introduced the compile-time const generic parameter `const MAX_CHAINED: u32 = 10` on the `Fsm` struct to protect the system against infinite recursion and cascading-loop anomalies.
- **New error variant:** Added `TransitionError::InfiniteLoopDetected` to explicitly handle safety violations when transition limits are exceeded.

### Changed
- Updated `Fsm::dispatch` and the runtime's internal signatures to fully support the `MAX_CHAINED` const generic parameter while preserving backward compatibility through default typing.
- Updated the documentation and test suites to cover strict type annotations and infinite-loop detection.

## [0.6.1] - 2026-02-10

### Fixed
- Resolved compiler type-inference issues in the test suites by adding explicit type annotations to `Fsm` instances.
- Fixed `step` signature errors in trait definitions and refined `dispatch` logic to ensure safety hooks are triggered correctly.

## [0.6.0] - 2026-02-01

### Added
- Initial stable release of `embedded-fsm`, supporting `no_std`, zero allocations, `forbid(unsafe_code)`, and lifecycle hooks (`on_enter`, `on_exit`, `on_transition`).
