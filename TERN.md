# tern's GPUI Kit

This branch, `tern/v0.11.0-shift-hover`, is GPUI Kit v0.11.0 with one
upstream commit backported and five changes of tern's own, for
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
- A layout for the editor's search panel in a narrow editor, which is not
  upstream: the search field keeps at least 120 pixels, and the buttons beside
  it wrap onto a line of their own when they do not fit, instead of squeezing
  the field until none of what is typed shows (terndotdev/tern#903). The
  replace field and its buttons wrap the same way. A panel wide enough for
  everything on one line looks as it does in v0.11.0.
- A shift-click on a link in selectable text, which is not upstream: it opens
  the link, and the link's handler hears the shift key, instead of extending
  the selection from the last click, which kept the link from opening
  (terndotdev/tern#1141). tern opens a web link the other way from its
  setting on shift-click. A shift-click on text still extends the selection.
- The window controls use the same rounded, neutral highlight around each
  icon on hover and press. The full button remains clickable
  (terndotdev/tern#1169).

Nothing else differs from v0.11.0. The tooltip commit is on upstream main,
after the v0.12.0 release, and upstream main needs a newer Rust than tern
builds with.

## When it goes away

When tern moves to a GPUI Kit release that contains d99c5b2, title bar regions,
the two search panel changes, shift-click on a link and compact window
control highlights, it drops this fork
for GPUI Kit. Until upstream has the last five, a newer release needs them
carried over onto it.

The older branches stay as they are, since older tern commits point at them:
`tern/v0.11.0-shift-link` lacks compact window control highlights,
`tern/v0.11.0-find-width` lacks the shift-click on a link,
`tern/v0.11.0-find-composition` lacks the search panel layout,
`tern/v0.11.0-title-bar-regions` lacks both search panel changes,
`tern/v0.11.0-upstream-tooltip` carries only the tooltip commit, and
`tern/v0.11.0` carries tern's earlier patch for the same tooltip behavior.
