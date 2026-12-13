//! Step 1, env: enabled, read-only and the resolved props.

use crate::contract::{Common, Component, Resolved};
use crate::runtime::commands::{self, ResolvedCommand};
use crate::runtime::env::{Env, Label};
use crate::style::{ComponentStyle, GlyphRole, accepted_variant};
use craft_theme::{ControlSize, Variant};
use craft_i18n::{Word, Words};
use egui::{Context, Id};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

/// What step 1 resolves.
pub(crate) struct EnvStep {
    pub enabled: bool,
    pub read_only: bool,
    pub size: ControlSize,
    pub glyphs: GlyphRole,
    /// The variant the component accepts for the one requested.
    pub variant: Variant,
    /// The variant as requested, which the style cache logs a fallback from.
    pub requested: Variant,
    pub label: Label,
    pub command: Option<Arc<ResolvedCommand>>,
}

/// The variant `asked` for, else the style's first, and the variant `C` accepts for it.
pub(crate) fn variants<C: Component>(asked: Option<Variant>) -> (Variant, Variant) {
    let default = <C::Style as ComponentStyle>::VARIANTS.first().copied().unwrap_or(Variant::SECONDARY);
    let requested = asked.unwrap_or(default);
    (requested, accepted_variant::<C::StyleKey, C::Style>(requested).variant)
}

/// Step 1, env: enabled = instance AND scopes AND the bound command's state; read-only = instance OR scopes;
/// size; variant; label.
/// `(requested, variant)` comes from `variants`.
pub(crate) fn env(ctx: &Context, env: &Env, common: &Common, (requested, variant): (Variant, Variant)) -> EnvStep {
    let command = common.command.as_ref().map(|command| commands::resolve_bound(ctx, &env.commands, command));
    let label = match (&common.label, &command) {
        (Label::Empty, Some(command)) => Label::Shared(translated_command_label(&env.words, command)),
        (label, _) => label.resolved(&env.words),
    };
    EnvStep {
        enabled: common.enabled.unwrap_or(true) && env.enabled && command.as_ref().is_none_or(|command| command.enabled),
        read_only: common.read_only == Some(true) || env.read_only,
        size: common.size.unwrap_or(env.size),
        glyphs: common.glyphs.unwrap_or(env.glyphs),
        variant,
        requested,
        label,
        command,
    }
}

/// `Resolved` over the frame's locals.
pub(crate) fn resolved<'p>(id: Id, step: &'p EnvStep, common: &'p Common) -> Resolved<'p> {
    Resolved {
        id,
        label: step.label.as_str(),
        label_value: &step.label,
        enabled: step.enabled,
        read_only: step.read_only,
        size: step.size,
        variant: step.variant,
        selected: common.selected,
        keeps_name: common.keeps_name,
        access_key: common.access_key,
        default_stop: common.default_stop,
        focus_request: common.focus_request,
        ltr_axis: common.ltr_axis,
        sizing: common.sizing,
        pad: 0.0,
        description: common.description.as_deref(),
        tooltip: common.tooltip.as_ref(),
        doc_key: common.doc_key,
        command: step.command.as_deref(),
    }
}

/// lishma: the label a control bound to `command` shows, in the scope's language. A command's catalogue label (one no
/// state retitles) is looked up as a command label: its id's `@id` row, then the plain row of its English text. Other
/// titles are the app's own and already in its language.
fn translated_command_label(words: &Words, command: &ResolvedCommand) -> Arc<str> {
    if command.catalog_label.as_deref() != Some(&*command.label) {
        return command.label.clone();
    }
    words.translated_label(command_word(&command.command.id, &command.label)).unwrap_or_else(|| command.label.clone())
}

/// The [`Word`] of a command's catalogue label. Words are `'static`; catalogue labels come from the registered command
/// sets and the app's catalogue, a fixed set, so each distinct pair is kept once for the life of the process.
fn command_word(id: &str, english: &str) -> Word {
    static KEPT: LazyLock<Mutex<HashMap<(String, String), Word>>> = LazyLock::new(Mutex::default);
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    *kept.entry((id.to_owned(), english.to_owned())).or_insert_with(|| {
        let id: &'static str = Box::leak(id.to_owned().into_boxed_str());
        let english: &'static str = Box::leak(english.to_owned().into_boxed_str());
        Word::keyed(id, english)
    })
}
