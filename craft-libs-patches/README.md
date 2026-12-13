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
