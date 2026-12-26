# tern's GPUI Kit

This branch, `tern/v0.11.0-image-lines`, starts from upstream
`2a6a1ba3cbf6eb2308552fd6808b709c33335801` with one
upstream commit backported and nine changes of tern's own, for
[tern](https://github.com/terndotdev/tern). tern takes every crate of this
workspace from it through `[patch.crates-io]` in its `Cargo.toml`, so there is
one copy of each.

## What it carries

- longbridge/gpui-kit d99c5b28e3c6b29db2df6e8972293f0bf1f6e3fe, "tooltip: Add
  an option to turn off the move transition" (#4330), cherry-picked onto
  this base with no changes. It adds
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
- Tooltips that go when the pointer does, which is not upstream
  (terndotdev/tern#1242):
  - `TooltipDefaults::with_hide_on_leave(true)`, which tern installs, hides a
    tooltip at the next frame after the pointer leaves its trigger. The grace
    period then only spares the next trigger the show delay.
  - No tooltip shows while the pointer is outside the window, GPUI's native
    ones included. GPUI keeps the pointer's last position, so a redraw used to
    find the trigger still hovered and bring its tooltip back for good. On
    Windows GPUI sends no `MouseExitEvent`, so the window losing its hovered
    state counts as well.
  - A trigger that is laid out but invisible, such as a row's button that shows
    only while the row is hovered, counts as removed, so its tooltip goes when
    a scroll or a key press hides the row under a still pointer.
- `TextareaState::set_line_layout` gives source line ranges a font family and
  padding, or hides their display rows without editing the text (terndotdev/tern#1190).
  The composer uses it for the body and closing fence of a code block.
  `TextareaState::set_collapsed_ranges` gives surplus opening markers and
  whitespace zero width until the caret or a selection enters them.
  Ordinary textareas keep their previous layout.
- Copied text that keeps the line breaks beside images and inline objects in a
  paragraph, which is not upstream (terndotdev/tern#1546). A drag over such a
  break used to join the lines on its two sides, a hard break's included.
- Images that keep the line they are written on in Markdown, which is not
  upstream (terndotdev/tern#1546). `TextView::markdown_image_lines(true)`, or
  `MarkdownExtensions::image_lines(true)`, puts a hard break where a soft one
  sets an image alone on its line off from the text beside it, and before the
  images that end a paragraph after its text. tern turns it on for the
  conversation's answers and plans, which T3 Code breaks the same way. The
  rules are in `crates/base/src/text/format/image_lines.rs`. Off, as it is by
  default, Markdown parses as it does in v0.11.0.

## Updating the fork

Review upstream monthly and at stable releases. Keep main aligned with
longbridge/main. Start a new versioned tern branch at a compatible upstream
commit and leave every pinned branch intact. This base takes 33 commits
after v0.11.0, before #4153 changes the control backgrounds replaced here.
It keeps gpui-pre 0.3.14 and notify 8.2. Review a move to notify 9 and any
fff-search behavior changes separately.

Replay each change above separately. Drop one only after testing equivalent
upstream behavior. On tern's pinned Rust, update all five overrides together
and check the locked graph for duplicate crates. Run scripts/verify and CI.
On Linux and macOS check tooltip movement, tooltips hiding as the pointer
leaves a trigger and the window, dragging, both sidebar widths,
window controls, Shift-click and Find and Replace wrapping at 120 px.
Check Korean composition with the macOS 2-Set input method and confirm an
external query replaces the field. Keep upstream ReplaceNext and ReplaceAll
tests alongside the composition tests. Record results before promotion.

To roll back the textarea change, restore the previous composer code, both
tern manifests and the lockfile from before the pin change
(kit `77de69f2e8003c4013df73f3e4f215ea2b953c60`). To roll back the image lines
alone, drop tern's calls to `markdown_image_lines` and pin
`6703950eb1a4f304533208a70a2cd4ae73f135cd`.

## When it goes away

When tern moves to a GPUI Kit release that contains d99c5b2, title bar regions,
the two search panel changes, shift-click on a link, compact window control
highlights, tooltip dismissal, textarea line layout, copied line breaks beside
images and image lines, it drops this fork for GPUI Kit. Until upstream has the
last nine, a newer release needs them carried over onto it.

The older branches stay as they are, since older tern commits point at them:
`tern/v0.11.0-textarea-layout` lacks the image lines and the copied line breaks
beside images,
`tern/v0.11.0-tooltip-hide` lacks the textarea layout methods,
`tern/v0.11.0-sync-2a6a1ba3` lacks the tooltips that go when the pointer does,
`tern/v0.11.0-shift-link` lacks compact window control highlights,
`tern/v0.11.0-find-width` lacks the shift-click on a link,
`tern/v0.11.0-find-composition` lacks the search panel layout,
`tern/v0.11.0-title-bar-regions` lacks both search panel changes,
`tern/v0.11.0-upstream-tooltip` carries only the tooltip commit, and
`tern/v0.11.0` carries tern's earlier patch for the same tooltip behavior.

## Candidate checks

These are the checks of the move to this base, at `4da98dc`.

On Linux x86_64, tern built with Rust 1.99 using the locked dependency graph.
Each of the five patched crates resolved once. The update kept both notify
versions and fff-search unchanged. In an isolated X11 session at 2× scale,
the light and dark window controls kept compact highlights in restored and
maximized windows. Edge clicks minimized, maximized, restored and closed the
window. These checks do not cover native macOS behavior, IME input or CI.
