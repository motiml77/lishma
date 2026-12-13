# craft-i18n (Hebrew only)

PdfCraft's Hebrew interface catalogs: `pdfcraft/.cargo/config.toml` points `CRAFT_I18N_DIR` at
this folder (`../craft-i18n`), as the project expects a craft-i18n checkout beside it.

- Source: https://github.com/storytold/craft-i18n at `866aff71dd63d8369eb100b9c432b5af1400c22a`
  (the commit in `pdfcraft/craft-i18n.rev`), trimmed to `locales/he/common.tsv` and
  `locales/he/pdfcraft.tsv`. Strings missing from that commit are added here.
- Licence: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
- Format: `context<TAB>English<TAB>Hebrew`, one row per line; see the header of each file.
