# gfx_motion engineering

- Run tests in release mode, then `cargo fmt` and `cargo clippy --release --all-targets -- -D warnings`.
- Read `docs/port.md` before changing algorithms, timing, ownership or native integration contracts.
- Keep the crate independent of UI, OS, clocks and third-party runtime dependencies.
- Preserve the pinned upstream source, license, defaults, state semantics and golden evidence.
- Add a regression test before each bug fix and semantic/edge tests for new features.
- Keep algorithms and responsibilities separate; do not retain redundant execution paths.
- Update the contract and feature coverage when changing invariants. Never label staged coverage
  as full Motion parity; unsupported native declarations must report an error.
