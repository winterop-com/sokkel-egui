//! A call tile is 16:9 and as wide as its room, its picture 16 percent of its width between 64 and
//! 160, and it says the person's name, their marks while muted or with a hand raised, and Speaking
//! while they speak, as the web's labels; none of it takes focus.

use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{CallTile, CallTileWords, KindColor, call_tile_height, call_tile_picture, install};

#[test]
fn the_picture_follows_the_tile() {
    assert_eq!(call_tile_picture(200.0), 64.0);
    assert_eq!(call_tile_picture(500.0), 80.0);
    assert_eq!(call_tile_picture(2000.0), 160.0);
    assert_eq!(call_tile_height(480.0), 270.0);
}

#[test]
fn a_tile_says_its_person_and_their_marks() {
    let harness = Harness::builder().with_size([960.0, 400.0]).build_ui(|ui| {
        install(ui.ctx(), &Default::default());
        ui.horizontal_top(|ui| {
            ui.allocate_ui(egui::vec2(480.0, 300.0), |ui| {
                let tile = ui.add(
                    CallTile::new("Margaret Lund")
                        .color(KindColor::Pink)
                        .muted(true)
                        .hand_raised(true)
                        .speaking(true),
                );
                assert_eq!(tile.rect.size(), egui::vec2(480.0, 270.0));
            });
            ui.allocate_ui(egui::vec2(400.0, 300.0), |ui| {
                ui.add(CallTile::new("Ada Berg").words(CallTileWords {
                    muted: "Mikrofon av".into(),
                    ..Default::default()
                }));
            });
        });
    });
    // the name at the foot, and the picture's name
    assert_eq!(harness.query_all_by_label("Margaret Lund").count(), 2);
    let picture = harness.get_by_role_and_label(Role::Image, "Margaret Lund");
    assert!((picture.rect().width() - 76.8).abs() < 1.0, "{:?}", picture.rect());
    assert!(harness.query_by_label("Muted").is_some());
    assert!(harness.query_by_label("Hand raised").is_some());
    assert_eq!(harness.query_all_by_label("Speaking").count(), 1);
    // a quiet, unmuted tile marks nothing
    assert_eq!(harness.query_all_by_label("Muted").count(), 1);
    assert!(harness.query_by_label("Mikrofon av").is_none());
    assert_eq!(harness.query_all_by_label("Ada Berg").count(), 2);
}
