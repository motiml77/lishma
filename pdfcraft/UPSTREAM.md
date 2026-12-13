# מקור הקוד — PdfCraft

התיקייה הזו היא עותק של PdfCraft (עורך וקורא PDF בקוד פתוח, ב-Rust) מאת ArtCraft.

- מקור: https://github.com/storytold/pdfcraft
- נלקח מ-commit: `8d72729cffdcdcb632da41a5f84075551330ca3a` (main, 2026-12-13)
- רישיון: MIT או Apache-2.0 — ראה `LICENSE-MIT`, `LICENSE-APACHE` ו-`NOTICE` (חובה לשמור אותם).

העבודה והשיפורים נעשים כאן, בתוך הריפו `lishma`. כללי העבודה של הפרויקט נמצאים ב-`AGENTS.md`
(ו-`CLAUDE.md` מפנה אליו).

## בנייה והרצה

```bash
cd pdfcraft
cargo run --release -p pdfcraft        # אפליקציית שולחן העבודה
cargo run --release -p pdfcraft-cli -- --help
```

בדיקות לספרייה ששונתה: `cargo fmt --check`, `cargo clippy -p <crate> -- -D warnings`, `cargo test -p <crate>`.
הבדיקה המלאה: `cargo xtask ci`.

## עדכון מהמקור

```bash
git clone --depth 1 https://github.com/storytold/pdfcraft.git /tmp/pdfcraft-upstream
# להשוות/למזג ידנית לתוך pdfcraft/ ולעדכן כאן את מספר ה-commit
```

הערה: קובצי ה-workflow שב-`pdfcraft/.github/` לא רצים כאן — GitHub מריץ רק את `.github/` שבשורש הריפו.
