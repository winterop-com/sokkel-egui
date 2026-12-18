//! The states every dashboard panel shares, after sokkel-ui's `PanelStateProps`, `PanelFailure`,
//! `StaleMark` and `LoadingOverlay`: loading, empty, failed with Retry, and stale. They stay apart,
//! so no reader takes a failure for no data.

use egui::{Galley, Id, Painter, Rect, Sense, TextWrapMode, Ui, WidgetText, pos2, vec2};
use std::sync::Arc;

use crate::{Icon, TextRole, Tokens, icons};

/// The words a dashboard panel says about how it stands, English by default, as the web's
/// `PANEL_STATE_WORDS` and the panel's empty line.
#[derive(Clone, Debug)]
pub struct PanelStateWords {
    /// Said in an empty panel's place.
    pub empty: String,
    /// Said in a failed panel's place when the app gives no words of its own.
    pub failed: String,
    /// The failure's button.
    pub retry: String,
    /// Said in a stale panel's mark when the app gives no time of its own.
    pub stale: String,
    /// The loading bar's name for a screen reader.
    pub loading: String,
}

impl Default for PanelStateWords {
    fn default() -> Self {
        Self {
            empty: "No data for this range.".into(),
            failed: "This panel could not load.".into(),
            retry: "Retry".into(),
            stale: "Not up to date.".into(),
            loading: "Loading".into(),
        }
    }
}

/// How long loading waits before it shows, as the web's `LoadingOverlay`, in seconds.
const LONG_WAIT: f64 = 0.3;

/// Whether the loading kept under `id` has lasted 300 ms, so a quick read never flickers; asks for
/// the frame it will have.
pub fn long_wait(ui: &Ui, id: Id, loading: bool) -> bool {
    let key = id.with("loading-since");
    if !loading {
        ui.data_mut(|d| d.remove::<f64>(key));
        return false;
    }
    let now = ui.input(|i| i.time);
    let since = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(key, || now));
    let waited = now - since;
    if waited < LONG_WAIT {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(LONG_WAIT - waited));
    }
    waited >= LONG_WAIT
}

/// The loading bar across the top of `rect`, as the web's `LoadingBar` over a panel: 2 tall, a
/// segment two fifths as wide in `primary` sliding across every 1.4 s, eased in and out (held at
/// its start while motion is off); named `label` for a screen reader as a progress bar.
pub fn loading_bar(ui: &Ui, id: Id, rect: Rect, label: &str) {
    let t = crate::tokens(ui.ctx());
    let track = Rect::from_min_size(rect.min, vec2(rect.width(), 2.0));
    let segment = track.width() * 0.4;
    let k = if super::sign_in_art::still(ui) {
        0.0
    } else {
        ui.ctx().request_repaint();
        let phase = (ui.input(|i| i.time) / 1.4).fract() as f32;
        super::sign_in_art::css_ease(0.42, 0.0, 0.58, 1.0, phase)
    };
    // the web's `translateX(-10%)` to `translateX(260%)` of the segment
    let x = track.left() + segment * (-0.1 + 2.7 * k);
    let bar = Rect::from_min_size(pos2(x, track.top()), vec2(segment, 2.0));
    ui.painter()
        .with_clip_rect(track.intersect(ui.clip_rect()))
        .rect_filled(bar, 1.0, t.color("primary"));
    let said = ui.interact(track, id.with("loading-bar"), Sense::hover());
    said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, label));
}

/// A stale panel's mark laid out: a 12 clock, 4, and since when in `text.xs`, cut short to
/// `max` wide; drawn with [`StaleMark::paint`] in `warning-ink`, as the web's `StaleMark`, by a
/// frame of its own, such as a chart's.
pub struct StaleMark {
    words: Arc<Galley>,
    said: String,
}

impl StaleMark {
    pub fn lay(ui: &Ui, t: &Tokens, said: &str, max: f32) -> Self {
        let words = WidgetText::from(TextRole::Help.rich(t, said)).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            (max - 16.0).max(1.0),
            TextRole::Help.font(t),
        );
        Self {
            words,
            said: said.to_owned(),
        }
    }

    pub fn size(&self) -> egui::Vec2 {
        vec2(16.0 + self.words.size().x, self.words.size().y.max(12.0))
    }

    /// Paints it with its left middle at `at`, in `ink` (`warning-ink`), its whole words said and
    /// in a tooltip.
    pub fn paint(self, ui: &Ui, painter: &Painter, id: Id, at: egui::Pos2, ink: egui::Color32) {
        let size = self.size();
        let rect = Rect::from_min_size(pos2(at.x, at.y - size.y / 2.0), size);
        icons::paint(painter, pos2(at.x + 6.0, at.y), Icon::Clock, 12.0, ink);
        painter.galley(pos2(at.x + 16.0, at.y - self.words.size().y / 2.0), self.words, ink);
        let said = ui.interact(rect, id.with("stale"), Sense::hover());
        said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &self.said));
        let _ = super::tooltip(said, self.said);
    }
}
