# tern's GPUI Kit

This branch, `tern/v0.11.0-upstream-tooltip`, is GPUI Kit v0.11.0 with one
upstream commit backported, for [tern](https://github.com/terndotdev/tern).
tern takes every crate of this workspace from it through `[patch.crates-io]`
in its `Cargo.toml`, so there is one copy of each.

## What it carries

- longbridge/gpui-kit d99c5b28e3c6b29db2df6e8972293f0bf1f6e3fe, "tooltip: Add
  an option to turn off the move transition" (#4330), cherry-picked onto the
  v0.11.0 tag with no changes. It adds
  `TooltipDefaults::with_move_transition(false)`, which tern installs so that
  a tooltip that takes over from another one shows in its own place and size
  at once.

Nothing else differs from v0.11.0. The commit is on upstream main, after the
v0.12.0 release, and upstream main needs a newer Rust than tern builds with.

## When it goes away

When tern moves to a GPUI Kit release that contains d99c5b2, it drops this
fork for GPUI Kit, keeps the `with_move_transition(false)` call, and this
branch is no longer needed.

The older branch `tern/v0.11.0` carries tern's earlier patch for the same
behavior. Older tern commits still point at it, so it stays as it is.
