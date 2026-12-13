//! Title… on a comment's card menu: a short title for the comment, kept as its subject (`/Subj`, ISO 32000 §12.5.6.2,
//! "text representing a short description of the subject being addressed by the annotation"), which other PDF
//! readers show too. The Comments panel shows it over the comment's text, and its search finds it
//! ([`crate::panels::comments_panel::title_of`]).

use craft::ui::contract::Bind;
use craft::ui::dialog::dialog_id;
use craft::ui::patterns::form_dialogs::{DialogFields, HostedParamDialog, Param, ParamDialog, ParamKind};
use pdfcraft_engine::Edit;

use crate::PdfCraftApp;

/// The dialog's key.
const KEY: &str = "comment.title";

/// The comment the open Title dialog names: `(page, index)` in the active document.
pub(crate) struct TitleDraft {
    pub page: usize,
    pub index: usize,
}

impl PdfCraftApp {
    /// Title… for the comment at `(page, index)` of the active document: the dialog opens with its title, if it has
    /// one.
    pub(crate) fn open_comment_title(&mut self, ctx: &egui::Context, page: usize, index: usize) {
        let Some((_, id)) = self.active_ids() else { return };
        let Some(a) = self.session.get(id).and_then(|doc| doc.info.annotations.iter().find(|a| a.page == page && a.index == index)) else {
            return;
        };
        let mut fields = DialogFields::new();
        fields.set("title", crate::panels::comments_panel::title_of(a).unwrap_or_default().as_str());
        self.comment_title = Some(TitleDraft { page, index });
        let dialog = HostedParamDialog::new(ctx, KEY, fields, |fields| {
            let params = vec![
                Param::new("title", tl!("Title"), ParamKind::text(""))
                    .hint(tl!("A short title, shown over the comment in the Comments panel"))
                    .full_width()
                    .select_on_focus(),
            ];
            ParamDialog::new(KEY, tl!("Comment title"), params).values(Bind::bound(fields))
        });
        crate::dialogs::host::open(self, dialog);
    }

    /// Takes the Title dialog's answer: OK sets the typed title (one undo step); an empty title removes it.
    pub(crate) fn comment_title_pass(&mut self, ctx: &egui::Context) {
        let Some(answer) = self.dialogs.take_by_id::<HostedParamDialog>(dialog_id(KEY)) else { return };
        let Some(draft) = self.comment_title.take() else { return };
        let Some(result) = answer.ok() else { return };
        let title = result.fields.text("title").unwrap_or_default().trim().to_owned();
        self.apply_edit(ctx, Edit::SetAnnotationInfo { page: draft.page, index: draft.index, author: None, subject: Some(title), icon: None });
    }
}
