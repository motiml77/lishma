# craft-fonts (Hebrew only)

The Hebrew interface face for PdfCraft's build: `pdfcraft/.cargo/config.toml` points
`CRAFT_FONTS_DIR` at this folder (`../craft-fonts`), as the project expects a craft-fonts
checkout beside it.

- Source: https://github.com/storytold/craft-fonts at `b076417b5880bd4154bd22f00695b1d28c6bea83`
  (the commit PdfCraft's CI and releases pin), trimmed to Noto Sans Hebrew.
- Noto Sans Hebrew v3.001, SIL Open Font License 1.1 (`fonts/noto-sans-hebrew/OFL.txt`);
  SHA-256 is in `fonts/manifest.txt`. The Regular face is upstream's; the Bold face is added here,
  from the same release (`NotoSansHebrew-v3.001.zip`, `NotoSansHebrew/full/ttf/`), so bold Hebrew
  in the interface (titles, author names, headings) draws in a bold face.
- The Windows installer build (`.github/workflows/pdfcraft-windows.yml` at lishma's root) uses the
  whole upstream craft-fonts checkout at the same commit, with this folder's Bold face added.
