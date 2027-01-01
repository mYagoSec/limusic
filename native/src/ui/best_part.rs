//! The small Best Part control shared by the main transport and Theater.

use std::sync::Arc;

use gpui::{div, prelude::*, AnyElement, FontWeight, Hsla};
use limusic_core::state::AppState;

use crate::{i18n::t, theme};

/// Shared Best Part action, styled compactly for the player bar or prominently over Theater artwork.
pub(super) fn pill(
    state: Arc<AppState>,
    target_secs: f64,
    background: Hsla,
    foreground: Hsla,
    prominent: bool,
) -> AnyElement {
    div()
        .id("best-part-pill")
        .occlude()
        .flex_none()
        .cursor_pointer()
        .h(gpui::px(if prominent { 36. } else { 26. }))
        .when(prominent, |d| d.px_4().text_sm())
        .when(!prominent, |d| d.px_2().text_xs())
        .rounded(theme::radius_4xl())
        .bg(background)
        .text_color(foreground)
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
