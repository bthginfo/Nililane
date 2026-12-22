//! Short words such as "+2" or "Goldtreffer!" that rise over a place in the scene. They
//! live outside the HUD root, so rebuilding the HUD never cuts one short.

use super::*;
use crate::{
    adventure::Adventure,
    tips::{POP_LIFE, POPS},
    world::StreetCamera,
};

/// The dark pill that keeps a word readable on sand and on snow.
#[derive(Component)]
pub(crate) struct Popup(usize);

pub(super) fn spawn(commands: &mut Commands, hud: &Hud) {
    for slot in 0..POPS {
        commands
            .spawn((
                Popup(slot),
                BackgroundColor(INK),
                BorderRadius::all(Val::Px(13.0)),
                Node {
                    position_type: PositionType::Absolute,
                    padding: UiRect::axes(Val::Px(11.0), Val::Px(3.0)),
                    ..default()
                },
                Visibility::Hidden,
                GlobalZIndex(-1),
                FocusPolicy::Pass,
            ))
            .with_child((
                Text::new(""),
                TextFont {
                    font: hud.fonts[Face::Bold as usize].clone(),
                    font_size: 25.0,
                    ..default()
                },
                TextColor(GOLD),
                TextLayout::new_with_no_wrap(),
                FocusPolicy::Pass,
            ));
    }
}

#[allow(clippy::type_complexity)]
pub(crate) fn animate_pops(
    game: Res<Game>,
    adventure: Res<Adventure>,
    ui_scale: Res<UiScale>,
    camera: Query<(&Camera, &GlobalTransform), With<StreetCamera>>,
    mut pills: Query<(
        &Popup,
        &Children,
        &mut BackgroundColor,
        &mut Node,
        &ComputedNode,
        &mut Visibility,
        &mut GlobalZIndex,
    )>,
    mut words: Query<(&mut Text, &mut TextFont, &mut TextColor)>,
) {
    let Ok((camera, view)) = camera.single() else {
        return;
    };
    let playing = game.panel == Panel::None
        && match game.view {
            View::Street => true,
            View::Adventure => adventure.screen == crate::adventure::Screen::Walk,
            _ => false,
        };
    for (slot, children, mut pill, mut node, computed, mut shown, mut layer) in &mut pills {
        let place = game
            .pops
            .0
            .get(slot.0)
            .filter(|_| playing)
            .and_then(|pop| Some((pop, camera.world_to_viewport(view, pop.at).ok()?)));
        let Some((pop, at)) = place else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        // Big news stands in front of the speech bubbles, small change behind them.
        layer.set_if_neq(GlobalZIndex(if pop.big { 1 } else { -1 }));
        let life = pop.age / POP_LIFE;
        // Up quickly, then a slow drift while the word fades.
        let rise = 1.0 - (1.0 - life).powi(3);
        let mut alpha = ((1.0 - life) / 0.35).clamp(0.0, 1.0);
        for &child in children {
            let Ok((mut text, mut font, mut color)) = words.get_mut(child) else {
                continue;
            };
            if text.0 != pop.text {
                text.0.clone_from(&pop.text);
                // The new width is only known after the next layout.
                alpha = 0.0;
            }
            let size = if pop.big { 29.0 } else { 22.0 };
            if font.font_size != size {
                font.font_size = size;
            }
            color.0 = if pop.big { SAND } else { GOLD }.with_alpha(alpha);
        }
        pill.0 = INK.with_alpha(alpha * 0.78);
        let at = at / ui_scale.0;
        let width = computed.size().x * computed.inverse_scale_factor();
        node.left = Val::Px(at.x - width * 0.5);
        node.top = Val::Px(at.y - 30.0 - 46.0 * rise);
        shown.set_if_neq(Visibility::Inherited);
    }
}
