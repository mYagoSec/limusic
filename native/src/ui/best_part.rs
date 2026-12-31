//! The small Best Part control shared by the main transport and Theater.

use std::sync::Arc;

use gpui::{div, prelude::*, AnyElement, FontWeight, Hsla};
use limusic_core::state::AppState;

use crate::i18n::t;

/// A floating, non-layout-affecting action. Its parent positions it over the Play/Pause control.
pub(super) fn pill(
    state: Arc<AppState>,
    target_secs: f64,
    background: Hsla,
    foreground: Hsla,
) -> AnyElement {
    div()
        .id("best-part-pill")
        .flex_none()
        .cursor_pointer()
        .px_2()
        .py_1()
        .rounded(gpui_component::theme::radius_4xl())
        .bg(background)
        .text_color(foreground)
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let _ = state.app.emit("best-part-used", serde_json::Value::Null);
            super::engine(&state, move |st| {
                Box::pin(async move {
                    let _ = st.user_seek(target_secs).await;
                })
            });
        })
        .child(t("player.best_part"))
        .into_any_element()
}
