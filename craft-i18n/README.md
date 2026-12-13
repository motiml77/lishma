# craft-i18n (PdfCraft's catalogs)

PdfCraft's interface catalogs: `pdfcraft/.cargo/config.toml` points `CRAFT_I18N_DIR` at this
folder (`../craft-i18n`), as the project expects a craft-i18n checkout beside it.

- Source: https://github.com/storytold/craft-i18n at `866aff71dd63d8369eb100b9c432b5af1400c22a`
  (the commit in `pdfcraft/craft-i18n.rev`), trimmed to `locales/<code>/common.tsv` and
  `locales/<code>/pdfcraft.tsv` of the languages PdfCraft offers. Every language is kept so that
  Preferences ▸ Interface language still offers them all and PdfCraft's language tests pass.
- Hebrew: the strings missing from that commit are translated here, at the end of
  `locales/he/pdfcraft.tsv` (below the line "Added in lishma"). PdfCraft opens in Hebrew until
  another language is chosen.
- Translators: `ATTRIBUTION.md` (from the same commit).
- Licence: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
- Format: `context<TAB>English<TAB>translation`, one row per line; see the header of each file.
