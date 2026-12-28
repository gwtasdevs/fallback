# AGENTS.md

## Project Overview
- This is a dll for x86 windows built with rust. It is intended to be injected into a video game (Guild Wars), and adds features to the game.
- `src/gw` contains code that hooks into the game, extracting relevant info and sometimes calling game functions.
- `src/ui` contains extra ui elements that are drawn on top of the game.
- Some of the modules are scriptable by the user with lua. A default set of lua scripts are in `default_scripts`.

## Setup commands
- Build: `cargo build`
- Run tests: `cargo test`
- Check formatting: `cargo fmt --check`
- Check code quality: `cargo clippy --all-targets -- -D warnings`

## Code style
- Keep code simple, do not over complicate things.
- Avoid using `.unwrap()` and `.expect()`.
- Prefer `#[expect]` over `#[allow]`, but when making changes ignore warnings about dead code - these can be reminders of work still to be done.

## Guardrails
- Do not modify `Cargo.lock` or `Cargo.toml` without asking first.
