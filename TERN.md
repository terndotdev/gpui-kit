# tern's GPUI Kit

This branch, `tern/v0.11.0-find-composition`, is GPUI Kit v0.11.0 with one
upstream commit backported and two changes of tern's own, for
[tern](https://github.com/terndotdev/tern). tern takes every crate of this
workspace from it through `[patch.crates-io]` in its `Cargo.toml`, so there is
one copy of each.

## What it carries

- longbridge/gpui-kit d99c5b28e3c6b29db2df6e8972293f0bf1f6e3fe, "tooltip: Add
  an option to turn off the move transition" (#4330), cherry-picked onto the
  v0.11.0 tag with no changes. It adds
  `TooltipDefaults::with_move_transition(false)`, which tern installs so that
  a tooltip that takes over from another one shows in its own place and size
  at once.
- `TitleBar::leading` and `TitleBar::trailing`, which are not upstream. Each
  sets a region at one end of the title bar, as wide as the column the
  application shows below it, and the region holds the room the title bar
  keeps on that edge: the traffic lights on macOS, the window controls on
  Linux and Windows. tern gives them its sidebar's and right panel's widths,
  so the top bar lines up with them without tern knowing how wide the window
  controls are. A title bar without regions draws as v0.11.0 does.
- A fix to the editor's search panel, which is not upstream: composing text in
  its field, as Korean, Japanese and Chinese input methods do, no longer puts
  the committed text back, selected, with the next syllable lost
  (terndotdev/tern#819). The panel compares the session's query with the one it
  wrote, not with its field, which also shows the text still being composed.

Nothing else differs from v0.11.0. The tooltip commit is on upstream main,
after the v0.12.0 release, and upstream main needs a newer Rust than tern
builds with.

## When it goes away

When tern moves to a GPUI Kit release that contains d99c5b2, title bar regions
and the search panel fix, it drops this fork for GPUI Kit. Until upstream has
the last two, a newer release needs them carried over onto it.

The older branches stay as they are, since older tern commits point at them:
`tern/v0.11.0-title-bar-regions` lacks the search panel fix,
`tern/v0.11.0-upstream-tooltip` carries only the tooltip commit, and
`tern/v0.11.0` carries tern's earlier patch for the same tooltip behavior.
