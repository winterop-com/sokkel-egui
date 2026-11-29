//! A guided tour of a page, after sokkel-ui's `Tour`.

use egui::{Color32, Context, Id, Key, Margin, Mesh, Order, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::{Button, ButtonSize, ButtonVariant, TextRole, tokens};

/// Which side of its target a step's card stands on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TourSide {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

/// One step of a tour: the part of the page it is about, by the name the page gave it with
/// [`tour_target`], its title, its words and the side its card stands on.
#[derive(Clone, Debug, Default)]
pub struct TourStep {
    pub target: Option<String>,
    pub title: String,
    pub body: String,
    pub side: TourSide,
}

impl TourStep {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            ..Self::default()
        }
    }

    /// The part of the page the step is about, by its name, as the web's `target` selector.
    pub fn target(mut self, target: impl Into<String>) -> Self {
        self.target = Some(target.into());
        self
    }

    pub fn side(mut self, side: TourSide) -> Self {
        self.side = side;
        self
    }
}

/// The words a tour says, each with an English default; `{step}` and `{steps}` are filled in.
#[derive(Clone, Debug)]
pub struct TourWords {
    /// Where the tour is (`tour.progress`).
    pub progress: String,
    pub back: String,
    pub next: String,
    pub done: String,
    pub skip: String,
}

impl Default for TourWords {
    fn default() -> Self {
        Self {
            progress: "{step} of {steps}".into(),
            back: "Back".into(),
            next: "Next".into(),
            done: "Done".into(),
            skip: "Skip tour".into(),
        }
    }
}

fn targets_id() -> Id {
    Id::unique("sokkel-tour-targets")
}

/// Names a part of the page a tour's step can be about, where it was drawn this frame: call it
/// as the part is drawn, before [`Tour::show`].
pub fn tour_target(ctx: &Context, name: &str, rect: Rect) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        let targets = d.get_temp_mut_or_default::<(u64, Vec<(String, Rect)>)>(targets_id());
        if targets.0 != pass {
            *targets = (pass, Vec::new());
        }
        targets.1.retain(|(one, _)| one != name);
        targets.1.push((name.to_owned(), rect));
    });
}

fn target_rect(ctx: &Context, name: &str) -> Option<Rect> {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(u64, Vec<(String, Rect)>)>(targets_id()))
        .filter(|(at, _)| *at == pass)
        .and_then(|(_, targets)| targets.into_iter().find(|(one, _)| one == name).map(|(_, rect)| rect))
}

/// A guided tour, as sokkel-ui's `Tour`: one step at a time, each a card 320 wide 12 from its target
/// on the step's side (flipped where there is no room), its target cut out of the page dimmed in
/// `scrim`, 4 around it, and outlined 2 in `primary`. A step with no target, or one not on the page,
/// dims the whole page and stands the card in the middle. The page under the dim takes no presses.
/// The card says where the tour is, the step's title and words, and Skip tour, Back and Next (Done
/// on the last); Enter moves on from Next, which has the focus, and Escape ends the tour.
pub struct Tour<'a> {
    id: Id,
    steps: &'a [TourStep],
    words: TourWords,
}

impl<'a> Tour<'a> {
    pub fn new(id: impl egui::AsIdSalt, steps: &'a [TourStep]) -> Self {
        Self {
            id: Id::unique(id),
            steps,
            words: TourWords::default(),
        }
    }

    pub fn words(mut self, words: TourWords) -> Self {
        self.words = words;
        self
    }

    /// Draws the tour over the page while `open`, at `step` (from 0); ending it sets `open` false
    /// and `step` back to 0.
    pub fn show(self, ctx: &Context, open: &mut bool, step: &mut usize) {
        if !*open || self.steps.is_empty() {
            return;
        }
        let t = tokens(ctx);
        let at = (*step).min(self.steps.len() - 1);
        let current = &self.steps[at];
        let screen = ctx.content_rect();
        let hole = current
            .target
            .as_deref()
            .and_then(|name| target_rect(ctx, name))
            .map(|rect| rect.expand(4.0));

        // the dim, with the target cut out of it, taking every press on the page
        egui::Area::new(self.id.with("spotlight"))
            .order(Order::Middle)
            .fixed_pos(screen.min)
            .interactable(true)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::click_and_drag());
                let scrim = t.color("scrim");
                match hole {
                    None => {
                        ui.painter().rect_filled(rect, 0.0, scrim);
                    }
                    Some(hole) => {
                        let radius = t.radius("control");
                        paint_dim_around(ui, rect, hole, f32::from(radius.nw), scrim);
                        ui.painter().rect_stroke(
                            hole,
                            radius,
                            Stroke::new(2.0, t.color("primary")),
                            StrokeKind::Outside,
                        );
                    }
                }
            });

        let width = 320.0;
        let card_id = self.id.with("card");
        // the card's height as last drawn, to place it on its side
        let height: f32 = ctx.data(|d| d.get_temp(card_id.with("height"))).unwrap_or(160.0);
        let place = match hole {
            None => screen.center() - vec2(width, height) / 2.0,
            // 12 from the target itself, inside the spotlight's 4
            Some(hole) => place_card(screen, hole.shrink(4.0), current.side, vec2(width, height)),
        };
        let last = at + 1 == self.steps.len();
        let mut end = false;
        let mut go: Option<usize> = None;
        let shown = egui::Area::new(card_id)
            .order(Order::Foreground)
            .fixed_pos(place)
            .show(ctx, |ui| {
                super::popup_frame(&t).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(width - 2.0 - 20.0);
                    ui.spacing_mut().item_spacing.y = 12.0;
                    self.head(ui, &t, current, at);
                    ui.add(
                        egui::Label::new(
                            TextRole::Body
                                .rich(&t, &current.body)
                                .color(t.color("muted-foreground")),
                        )
                        .wrap(),
                    );
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if ui
                            .add(
                                Button::new(&self.words.skip)
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm),
                            )
                            .clicked()
                        {
                            end = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let word = if last { &self.words.done } else { &self.words.next };
                            let next = ui.add(Button::new(word).size(ButtonSize::Sm));
                            // the focus starts on Next, so Enter moves on
                            let focused_step = card_id.with("focused");
                            if ui.data(|d| d.get_temp::<usize>(focused_step)) != Some(at) {
                                next.request_focus();
                                ui.data_mut(|d| d.insert_temp(focused_step, at));
                            }
                            if next.clicked() {
                                if last {
                                    end = true;
                                } else {
                                    go = Some(at + 1);
                                }
                            }
                            if at > 0
                                && ui
                                    .add(
                                        Button::new(&self.words.back)
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm),
                                    )
                                    .clicked()
                            {
                                go = Some(at - 1);
                            }
                        });
                    });
                });
            });
        let drawn = shown.response.rect.height();
        if (drawn - height).abs() > 0.5 {
            ctx.data_mut(|d| d.insert_temp(card_id.with("height"), drawn));
            ctx.request_repaint();
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            end = true;
        }
        if let Some(next) = go {
            *step = next;
        }
        if end {
            *open = false;
            *step = 0;
            ctx.data_mut(|d| d.remove::<usize>(card_id.with("focused")));
        }
    }

    /// The step's title, and where the tour is at the line's end, on the title's first baseline.
    fn head(&self, ui: &mut Ui, t: &crate::Tokens, current: &TourStep, at: usize) {
        let width = ui.available_width();
        let progress = self
            .words
            .progress
            .replace("{step}", &(at + 1).to_string())
            .replace("{steps}", &self.steps.len().to_string());
        let said = egui::WidgetText::from(TextRole::Help.rich(t, &progress)).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            TextRole::Help.font(t),
        );
        let title = egui::WidgetText::from(TextRole::Action.rich(t, &current.title)).into_galley(
            ui,
            Some(egui::TextWrapMode::Wrap),
            (width - said.size().x - 8.0).max(1.0),
            TextRole::Action.font(t),
        );
        let (rect, response) = ui.allocate_exact_size(vec2(width, title.size().y.max(said.size().y)), Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &progress));
        // the step count's baseline on the title's first line
        let first = title
            .rows
            .first()
            .map_or(0.0, |row| row.pos.y + row.row.glyphs.first().map_or(0.0, |g| g.pos.y));
        let own = said
            .rows
            .first()
            .map_or(0.0, |row| row.pos.y + row.row.glyphs.first().map_or(0.0, |g| g.pos.y));
        ui.painter().galley(rect.min, title, t.color("popover-foreground"));
        ui.painter().galley(
            pos2(rect.right() - said.size().x, rect.top() + first - own),
            said,
            t.color("muted-foreground"),
        );
    }
}

/// Where a card of `size` stands, 12 from the target `hole` on `side`, flipped where the screen has no room
/// there, and held inside the screen 8 from its edges.
fn place_card(screen: Rect, hole: Rect, side: TourSide, size: egui::Vec2) -> Pos2 {
    let gap = 12.0;
    let fits = |side: TourSide| match side {
        TourSide::Bottom => hole.bottom() + gap + size.y <= screen.bottom(),
        TourSide::Top => hole.top() - gap - size.y >= screen.top(),
        TourSide::Right => hole.right() + gap + size.x <= screen.right(),
        TourSide::Left => hole.left() - gap - size.x >= screen.left(),
    };
    let flipped = |side: TourSide| match side {
        TourSide::Bottom => TourSide::Top,
        TourSide::Top => TourSide::Bottom,
        TourSide::Left => TourSide::Right,
        TourSide::Right => TourSide::Left,
    };
    let side = if fits(side) || !fits(flipped(side)) {
        side
    } else {
        flipped(side)
    };
    let at = match side {
        TourSide::Bottom => pos2(hole.center().x - size.x / 2.0, hole.bottom() + gap),
        TourSide::Top => pos2(hole.center().x - size.x / 2.0, hole.top() - gap - size.y),
        TourSide::Right => pos2(hole.right() + gap, hole.center().y - size.y / 2.0),
        TourSide::Left => pos2(hole.left() - gap - size.x, hole.center().y - size.y / 2.0),
    };
    let inside = screen.shrink(8.0);
    pos2(
        at.x.clamp(inside.left(), (inside.right() - size.x).max(inside.left())),
        at.y.clamp(inside.top(), (inside.bottom() - size.y).max(inside.top())),
    )
}

/// The dim over `rect` with `hole` left out of it, its corners rounded by `radius`.
fn paint_dim_around(ui: &Ui, rect: Rect, hole: Rect, radius: f32, color: Color32) {
    let painter = ui.painter();
    let hole = hole.intersect(rect);
    // above, below, and either side of the hole
    painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.right(), hole.top())), 0.0, color);
    painter.rect_filled(
        Rect::from_min_max(pos2(rect.left(), hole.bottom()), rect.max),
        0.0,
        color,
    );
    painter.rect_filled(
        Rect::from_min_max(pos2(rect.left(), hole.top()), pos2(hole.left(), hole.bottom())),
        0.0,
        color,
    );
    painter.rect_filled(
        Rect::from_min_max(pos2(hole.right(), hole.top()), pos2(rect.right(), hole.bottom())),
        0.0,
        color,
    );
    // each corner of the hole between its square point and the rounded edge
    let radius = radius.min(hole.width() / 2.0).min(hole.height() / 2.0);
    if radius <= 0.0 {
        return;
    }
    let corners = [
        (hole.left_top(), vec2(1.0, 1.0), 180.0_f32),
        (hole.right_top(), vec2(-1.0, 1.0), 270.0),
        (hole.right_bottom(), vec2(-1.0, -1.0), 0.0),
        (hole.left_bottom(), vec2(1.0, -1.0), 90.0),
    ];
    let mut mesh = Mesh::default();
    for (corner, inward, from) in corners {
        let center = corner + inward * radius;
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(corner, color);
        let steps = 8;
        for i in 0..=steps {
            let angle = (from + 90.0 * i as f32 / steps as f32).to_radians();
            mesh.colored_vertex(center + vec2(angle.cos(), angle.sin()) * radius, color);
        }
        for i in 0..steps {
            mesh.add_triangle(base, base + 1 + i, base + 2 + i);
        }
    }
    painter.add(mesh);
}
