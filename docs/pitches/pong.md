# Pong

**Status:** pitch, nothing built yet beyond a window.

## Problem

The missing skill is not building, it is finishing. Five earlier game projects
stopped at the point where the architecture looked good and before anything was
playable by anyone else. None was ever released.

Pong exists to walk the whole release pipeline once, end to end, on a game too
small to have an architecture worth stopping to admire. It is the first rung of
a five-game ladder (pong, breakout, sokoban, tower defense, tower defense with
Lua) that ends at the colony sim.

## Solution

Two-player Pong: one screen, two paddles on the keyboard, one ball.

The architecture it implies is **none, on purpose**. No hexagon, no ports, no
ECS, no data-driven anything. A single `main.rs` is the target rather than a
concession, because a design worth admiring is this project's failure mode, not
its goal. The hexagon starts at sokoban, where undo gives it a reason to exist.

## Interfaces it touches

- `macroquad` 0.4.16 for window, input, shapes and text.
- `miniquad` pinned to `LinuxBackend::WaylandWithX11Fallback`. The default is
  `X11Only` and it panics rather than falling back, which is how the first run
  failed on this machine.
- `gfxenv` on NixOS, without which the binary cannot find the libraries it
  opens with `dlopen` at runtime.
- itch.io for distribution.

## Scope

In:

- two paddles, local two players, keyboard only
- ball with bounce and speed that rises during a rally
- score, win condition, restart
- a start screen and a game over screen
- a downloadable build and an itch.io page

Out, explicitly:

- an AI opponent, and therefore any difficulty setting
- sound (breakout is where the finish bar rises, not here)
- settings, resolution options, any menu beyond start and game over
- networking, replays, saved state, determinism
- sprites, art, shaders
- any abstraction added for a later game in the ladder
- Steam

## Open questions

One, and it is the one that decides whether this counts as released:

- **How does a macroquad binary built on NixOS run on someone else's Linux?**
  It links glibc from the nix store and opens its graphics libraries with
  `dlopen`, which is exactly what `gfxenv` papers over locally. A stranger
  downloading a tarball has no `gfxenv`. This needs a research note before the
  build is promised to anyone.

Everything else about Pong is known. There is nothing here to research and no
decision worth recording.

## Testing and success

Collision and scoring are worth tests; rendering is not. The test command is
`cargo test`, and it is expected to stay small.

Done means four things, and the fourth is the one that has never happened:

1. it runs from a downloaded build, not from `cargo run`
2. it has a start, a loss and a way to restart
3. it has an itch.io page with a gif and three lines of text
4. **a person who is not the author has played it**
