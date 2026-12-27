// SPDX-License-Identifier: Apache-2.0
//! Tells the player when progress cannot be written, once after each start. The round goes on beneath it.

use crate::{
    book::Book,
    frame::tr,
    ui::{self, Fonts, Free, INK, Moves, PAPER, label, paper},
};
use bevy::prelude::*;

/// Seconds that it can be read.
const LONG: f32 = 9.0;

/// Holds the card, with the seconds since it came.
#[derive(Component)]
struct Unsaved(f32);

pub struct UnsavedPlugin;

impl Plugin for UnsavedPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (tell, leave));
    }
}

fn tell(mut commands: Commands, book: Res<Book>, fonts: Res<Fonts>, mut told: Local<bool>) {
    if *told || !book.has_failed() {
        return;
    }
    *told = true;
    let top = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Start,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let card = Node {
        max_width: px(350),
        margin: UiRect::top(px(12)),
        padding: UiRect::axes(px(20), px(13)),
        border_radius: BorderRadius::all(px(22)),
        ..default()
    };
    // Above everything but the curtain.
    commands.spawn((Unsaved(0.0), Free, top, GlobalZIndex(40), Pickable::IGNORE)).with_children(|p| {
        let falls = Moves { from: Vec2::new(0.0, -26.0), ..Moves::up(0.1) };
        p.spawn((falls, ui::unseen(), paper(PAPER), card)).with_child((
            label(tr(&book, "save.failed"), &fonts.bold, 18.0, INK),
            TextLayout::justify(Justify::Center),
        ));
    });
}

fn leave(
    mut commands: Commands,
    time: Res<Time>,
    mut all: Query<(Entity, &mut Unsaved, &Children)>,
    mut cards: Query<&mut Moves>,
) {
    for (e, mut card, children) in &mut all {
        let before = card.0;
        card.0 += time.delta_secs();
        if before < LONG && card.0 >= LONG {
            for child in children {
                if let Ok(mut m) = cards.get_mut(*child) {
                    (m.leaving, m.t) = (true, 0.0);
                }
            }
        }
        if card.0 > LONG + 1.0 {
            commands.entity(e).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::Args;

    #[test]
    fn a_save_that_fails_is_told_once() {
        // A file stands where the folder should be, so nothing can be written there.
        let file = std::env::temp_dir().join(format!("falatide-closed-{}", std::process::id()));
        std::fs::write(&file, "x").unwrap();
        let mut book =
            Book::open(&Args { auto: true, save: Some(file.join("saves").display().to_string()), ..default() });
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(UnsavedPlugin)
            .insert_resource(Fonts { bold: default(), text: default() });
        let cards = |app: &mut App| app.world_mut().query::<&Unsaved>().iter(app.world()).count();
        assert!(!book.has_failed());
        book.save.writes += 1;
        app.insert_resource(book);
        app.update();
        assert_eq!(cards(&mut app), 0, "nothing was lost yet");
        for _ in 0..3 {
            app.world_mut().resource_mut::<Book>().finish();
            app.update();
            assert_eq!(cards(&mut app), 1);
            let text = app.world_mut().query::<&Text>().single(app.world()).unwrap();
            assert!(text.0.contains("saved"), "{}", text.0);
        }
        assert!(app.world().resource::<Book>().has_failed());
        std::fs::remove_file(&file).unwrap();
    }
}
