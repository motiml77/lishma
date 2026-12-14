# craft-libs patches

Local copies of storytold/craft-libs crates that PdfCraft builds with in place of the upstream ones,
through `[patch."https://github.com/storytold/craft-libs"]` in `pdfcraft/Cargo.toml`. Each copy is
taken from the craft-libs revision PdfCraft pins (`9888a585552d872ec94734daf064f96a0a25c41e`) and
differs from it only as listed here. When PdfCraft moves to a new craft-libs revision, copy the crate
again from that revision and re-apply the change (or drop the patch if upstream fixed it).

## ui-contract (`craft-ui-contract`)

- `src/contract/steps/env.rs`: a control bound to a command showed the command's English catalogue
  label as is, so framework menus (the panel menu's Float, Close, Move Panel To…, Close Tab Group)
  and command buttons stayed English in every language. The label is now looked up as a command
  label in the scope's words: its id's `@id` row, then the plain row of its English text
  (`translated_command_label`). Titles a state sets are the app's own and are left alone.
- `Cargo.toml`: workspace fields written out; framework dependencies point at the same pinned
  revision; dev-dependencies and the test target are left out (the tests stay upstream).

## review (`craft-review`)

- `src/comments.rs`: `CommentThread` has an optional `title` (serde default `None`), which the comments
  search matches too (`matches`).
- `src/ui/comments/row.rs`: a card shows its thread's title, in the body's strong face, over the
  comment's text.
- `src/ui/*/stories.rs`: the stories' threads name no title.
- `Cargo.toml`: as for ui-contract; the lib's own test target is off (`test = false`).
- `src/ui/comments.rs`: a card with a title is named by it first (its accessible name).
- `CommentsPanelState::titles_only` (in `src/ui/comments.rs`) and `CommentRow::compact` (in `src/ui/comments/row.rs`):
  a titles-only list, where each card but the lead's shows its title (else its comment's first line) and its author.
- `src/ui/annotate/tool.rs`: `DrawOptions::straight` (and Shift, with either setting) draws Ink and freehand highlight
  strokes as straight lines from the drag's start to the pointer, level or plumb within `STRAIGHT_SNAP_DEGREES`
  (`straight_end`).
