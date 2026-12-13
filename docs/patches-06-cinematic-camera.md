# Patch 06 — the cinematic camera: trace first, then hook

Status: tracing plan, no code yet. Written 2026-12-13 15:10.

## The symptom, from the player's side

In the prologue, when the mission cuts to a scripted shot:

- the view stays near the character (inside walls, under floor geometry), it does not
  follow the cut,
- the mission never advances — the script is waiting on something that never becomes
  true,
- memory is **not** the cause: `card's own in use 4665 / 5261 MB`, no
  `TileHeap used == total`, no new crash entry while it happens.

Both symptoms are one root cause: the cutscene's camera is never driven by us.

## What the tree already knows

`crates/larp-game/src/hooks.rs:2207-2230` (a lab note from 2026-12-04, same hook):

> asking for the camera's hash at the camera switch (`title+0x1DBBD50`) or holding the
> director's phone flags (`+0xBEB` to `+0xBEE`) **leaves the camera at the hips**; the
> class `camFirstPersonOrFreeCam` (factory `title+0x3236360`) ships no metadata.

`crates/larp-hle/src/fov.rs:10`:

> Cutscenes and cinematic cameras are left alone.

and `fov.rs:128` short-circuits on `vehicle::is_cinematic_camera_active()`.

So we *detect* the situation and then deliberately do nothing with it. There is no
`cinematic` / `director` / `letterbox` implementation anywhere in `larp-game` or
`larp-hle` (grep, 2026-12-13).

## The handle we do have

```rust
// crates/larp-hle/src/vehicle.rs:450
pub fn is_cinematic_camera_active() -> bool
// reads three director globals: 0x144e747b0, 0x1420096c3, 0x14123ede3
// returns (active, director_name) from cinematic_camera_active_in(base)
```

That is a working "is a non-gameplay camera rendering" predicate, already used by the FOV
patch, and it logs at `debug` when the value flips
(`vehicle controls: cinematic camera changed`).

## Step 1 — trace (no rebuild needed)

Run the game as usual with the vehicle module's debug on:

```
set LARP_LOG=larp_hle::vehicle=debug
```

Then reproduce a cutscene. What to collect:

1. does `cinematic camera changed` flip to `true` at the cut, and which `director` name;
2. at the same moment, does our camera-frame code run at all — `fov.rs` writes the
   frame's vertical FOV when a FOV setting is not "the title's own", and it should be
   silent during a cinematic (`fov.rs:128`);
3. whether the render camera matrix we feed the upscaler (`hooks.rs:277-294`,
   `camera: 0xC0`, sixteen floats) is the third-person gameplay matrix during the cut.

Item 3 is the likely smoking gun: if that matrix keeps being the gameplay camera while
the title's own cutscene camera exists, everything downstream (upscaler, frame
generation, our own overlay) renders the wrong shot.

## Step 2 — the two candidate fixes

- **A. we are overwriting it** — if the trace shows our code writing the camera frame (or
  the matrix) during `cinematic == true`, the fix is a guard: skip our write while a
  director camera is active. Small, no shader change, no re-translation.
- **B. the title never binds it** — if the trace shows the title's own logic skipping the
  cutscene camera (for instance because a script branch tests a native we do not
  implement), the fix is an HLE hook at the switch site (`title+0x1DBBD50`, per the
  2026-12-04 note) and possibly a stub for the native the branch tests. Bigger, and it
  needs the native identified first.

Decide between them **only after** the trace. Do not hook the switch site on a guess: the
2026-12-04 note says a naive hook there parks the camera at the hips, which is exactly
what we are trying to get away from.

## Acceptance

- a prologue cutscene plays from the scripted angle for its full length;
- the mission advances to its next objective without a manual skip;
- `cinematic camera changed` flips true→false exactly at the cut boundaries.
