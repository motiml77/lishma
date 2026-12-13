//! Like `shot`, but opens several PDFs, so the document tab strip shows many tabs (a development aid).
use std::time::{Duration, Instant};

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use pdfcraft_ui_egui::PdfCraftApp;

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let out = args.next().ok_or("usage: shot_tabs <out.png> [file.pdf …] [--option value …]")?;
    let (mut files, mut opts, mut clicks) = (Vec::new(), Vec::new(), Vec::new());
    let (mut size, mut scale) = (egui::vec2(1440.0, 900.0), 2.0f32);
    while let Some(a) = args.next() {
        match a.strip_prefix("--") {
            Some("size") => {
                let v = args.next().unwrap_or_default();
                let (w, h) = v.split_once('x').ok_or("--size WxH")?;
                size = egui::vec2(w.parse().map_err(|_| "bad width")?, h.parse().map_err(|_| "bad height")?);
            }
            Some("scale") => scale = args.next().and_then(|v| v.parse().ok()).ok_or("bad --scale")?,
            // `--click label`: once the documents are drawn, click the widget with this label (repeatable, in order).
            Some("click") => clicks.push(args.next().unwrap_or_default()),
            Some(k) => opts.push((k.to_string(), args.next().unwrap_or_default())),
            None => files.push(a),
        }
    }
    // The interface fonts of the language asked for, as the desktop app installs them at start.
    let lang = opts
        .iter()
        .rev()
        .find(|(k, _)| k == "language")
        .map_or(pdfcraft_ui_egui::i18n::Lang::EN, |(_, v)| pdfcraft_ui_egui::i18n::Lang::from_pref(v));
    let mut harness = Harness::builder().with_size(size).with_pixels_per_point(scale).build_eframe(move |cc| {
        // The framework runtime drives every frame; the app panics on its first pass without it.
        let spec = craft::ui::InstallSpec::new(craft::host::target::ShellInfo::default(), std::sync::Arc::new(craft::window::system::NoWindows));
        if let Err(e) = craft::ui::shell::embed::install(&cc.egui_ctx, spec, &pdfcraft_ui_egui::fonts::ui_fonts(lang)) {
            eprintln!("shot: the runtime could not be installed: {e}");
            std::process::exit(1);
        }
        let mut app = PdfCraftApp::new(&cc.egui_ctx);
        for f in &files {
            let bytes = std::fs::read(f).unwrap_or_default();
            let name = std::path::Path::new(f).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if let Err(e) = app.open_bytes(&cc.egui_ctx, &name, Some(f.clone()), bytes) {
                eprintln!("shot: {f}: {e}");
            }
        }
        for (k, v) in &opts {
            if let Err(e) = app.set_option(&egui::Context::default(), k, v) {
                eprintln!("shot: --{k} {v}: {e}");
            }
        }
        app
    });
    settle(&mut harness);
    for label in &clicks {
        // The exact label first, else the first label that contains it (menu titles carry their access key).
        match harness.query_all_by_label(label).next().or_else(|| harness.query_all_by_label_contains(label).next()) {
            Some(node) => node.click(),
            None => {
                let labels: Vec<String> = harness.query_all(egui_kittest::kittest::By::new()).filter_map(|n| n.accesskit_node().label()).collect();
                eprintln!("shot: --click {label}: no widget has this label; labels: {labels:?}");
            }
        }
        settle(&mut harness);
    }
    let image = harness.render()?;
    let (w, h) = (image.width(), image.height());
    let out_img = craft_image_codecs::Image::from_u8(w, h, craft_image_codecs::ChannelLayout::Rgba, image.into_raw()).map_err(|e| e.to_string())?;
    let encoded = craft_image_codecs::encode(&out_img, craft_image_codecs::Format::Png, &craft_image_codecs::EncodeOptions::default())
        .map_err(|e| e.to_string())?;
    std::fs::write(&out, encoded).map_err(|e| e.to_string())?;
    eprintln!("shot: wrote {out} ({w}x{h})");
    Ok(())
}

/// Runs frames until the pages are drawn (at most 20 seconds).
fn settle(harness: &mut Harness<'_, PdfCraftApp>) {
    let start = Instant::now();
    harness.run_steps(4);
    while start.elapsed() < Duration::from_secs(20) {
        harness.run_steps(2);
        if !harness.state().render_pending() {
            harness.run_steps(3);
            if !harness.state().render_pending() {
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}
