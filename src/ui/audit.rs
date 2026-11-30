//! Optional layout check for the interface. With `NILILANE_UI_AUDIT` set, the game
//! logs every card that leaves the window, overlaps another card of the HUD or lets
//! its content spill over its edge. Each finding is logged once per screen layout.

use std::collections::HashSet;

use bevy::{prelude::*, ui::OverflowAxis, window::PrimaryWindow};

/// Marks the rounded panels the interface is built from, see [`super::card`].
#[derive(Component)]
pub(crate) struct Card;

/// Tolerance in physical pixels for rounding and borders.
const SLACK: f32 = 2.0;

#[derive(Clone, Copy)]
struct Area {
    min: Vec2,
    max: Vec2,
}

impl Area {
    fn of(node: &ComputedNode, transform: &GlobalTransform) -> Self {
        let center = transform.translation().truncate();
        let half = node.size() * 0.5;
        Self {
            min: center - half,
            max: center + half,
        }
    }

    fn empty(self) -> bool {
        self.max.x - self.min.x < 1.0 || self.max.y - self.min.y < 1.0
    }

    fn overlap(self, other: Self) -> Vec2 {
        (self.max.min(other.max) - self.min.max(other.min)).max(Vec2::ZERO)
    }

    fn spills(self, outer: Self) -> bool {
        self.min.x < outer.min.x - SLACK
            || self.min.y < outer.min.y - SLACK
            || self.max.x > outer.max.x + SLACK
            || self.max.y > outer.max.y + SLACK
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn audit(
    time: Res<Time<Real>>,
    window: Single<&Window, With<PrimaryWindow>>,
    cards: Query<Entity, With<Card>>,
    nodes: Query<(
        &ComputedNode,
        &GlobalTransform,
        &InheritedVisibility,
        &Node,
        Option<&Children>,
    )>,
    parents: Query<&ChildOf>,
    texts: Query<&Text>,
    shade: Query<&super::feel::Backdrop>,
    buttons: Query<(Entity, &super::ButtonAction)>,
    layers: Query<&ZIndex>,
    mut state: Local<(Option<bool>, f32)>,
    mut seen: Local<HashSet<String>>,
) {
    let enabled = *state
        .0
        .get_or_insert_with(|| std::env::var_os("NILILANE_UI_AUDIT").is_some());
    let now = time.elapsed_secs();
    if !enabled || now - state.1 < 0.8 {
        return;
    }
    state.1 = now;
    let screen = Area {
        min: Vec2::ZERO,
        max: window.physical_size().as_vec2(),
    };
    // Nodes in the middle of a pop or slide animation are skipped: their scale is
    // not one, so their drawn place differs from the layout.
    let settled = |transform: &GlobalTransform| {
        let (scale, ..) = transform.to_scale_rotation_translation();
        (scale - Vec3::ONE).abs().max_element() < 0.005
    };
    let area = |entity: Entity| {
        nodes
            .get(entity)
            .ok()
            .filter(|(_, transform, visible, ..)| visible.get() && settled(transform))
            .map(|(node, transform, ..)| Area::of(node, transform))
            .filter(|area| !area.empty())
    };
    let name = |entity: Entity| first_text(entity, &nodes, &texts).unwrap_or_default();
    let shown: Vec<(Entity, Area)> = cards
        .iter()
        .filter_map(|card| area(card).map(|a| (card, a)))
        .collect();
    let inside = |inner: Entity, outer: Entity| {
        let mut at = inner;
        while let Ok(parent) = parents.get(at) {
            at = parent.parent();
            if at == outer {
                return true;
            }
        }
        false
    };
    let mut report = |line: String| {
        if seen.insert(line.clone()) {
            warn!("UI-AUDIT {line}");
        }
    };
    let size = window.physical_size();
    // Cards and buttons inside a scrolling or clipping area may lie beyond the window.
    let clipped = |entity: Entity| {
        let mut at = entity;
        while let Ok(parent) = parents.get(at) {
            at = parent.parent();
            if let Ok((.., style, _)) = nodes.get(at)
                && (style.overflow.x != OverflowAxis::Visible
                    || style.overflow.y != OverflowAxis::Visible)
            {
                return true;
            }
        }
        false
    };
    // Buttons never cover each other, in the HUD or in a dialog.
    let pressable: Vec<(Entity, Area)> = buttons
        .iter()
        .filter(|(_, button)| !button.closes_dialog())
        .filter_map(|(button, _)| area(button).map(|a| (button, a)))
        .collect();
    // A button without words is named by what it does.
    let button_name = |entity: Entity| {
        let words = name(entity);
        if words.is_empty() {
            buttons
                .get(entity)
                .map(|(_, button)| format!("{:?}", button.action))
                .unwrap_or_default()
        } else {
            words
        }
    };
    for (i, &(one, a)) in pressable.iter().enumerate() {
        if a.spills(screen) && !clipped(one) {
            report(format!(
                "{}x{}: Knopf „{}“ ragt aus dem Fenster ({:.0},{:.0} – {:.0},{:.0})",
                size.x,
                size.y,
                button_name(one),
                a.min.x,
                a.min.y,
                a.max.x,
                a.max.y
            ));
        }
        for &(two, b) in &pressable[i + 1..] {
            let cut = a.overlap(b);
            if cut.x > SLACK && cut.y > SLACK && !inside(one, two) && !inside(two, one) {
                report(format!(
                    "{}x{}: Knöpfe „{}“ und „{}“ überdecken sich ({:.0} × {:.0})",
                    size.x,
                    size.y,
                    button_name(one),
                    button_name(two),
                    cut.x,
                    cut.y
                ));
            }
        }
    }
    // An open dialog dims the HUD root; the HUD below it may then be covered.
    let modal = shade.iter().any(|backdrop| backdrop.0.alpha() > 0.0);
    for (i, &(card, a)) in shown.iter().enumerate() {
        if a.spills(screen) && !clipped(card) {
            report(format!(
                "{}x{}: Karte „{}“ ragt aus dem Fenster ({:.0},{:.0} – {:.0},{:.0})",
                size.x,
                size.y,
                name(card),
                a.min.x,
                a.min.y,
                a.max.x,
                a.max.y
            ));
        }
        // World labels and pointers lie below the HUD on purpose.
        let below = |entity: Entity| layers.get(entity).is_ok_and(|z| z.0 < 0);
        if !modal && !below(card) {
            for &(other, b) in shown[i + 1..].iter().filter(|(other, _)| !below(*other)) {
                let cut = a.overlap(b);
                if cut.x > SLACK && cut.y > SLACK && !inside(card, other) && !inside(other, card) {
                    report(format!(
                        "{}x{}: Karten „{}“ und „{}“ überlappen ({:.0} × {:.0})",
                        size.x,
                        size.y,
                        name(card),
                        name(other),
                        cut.x,
                        cut.y
                    ));
                }
            }
        }
        if let Some(spill) = spilled(card, a, &nodes) {
            report(format!(
                "{}x{}: In „{}“ ragt „{}“ über den Rand",
                size.x,
                size.y,
                name(card),
                name(spill)
            ));
        }
    }
}

/// The first descendant that reaches past the card, unless a clipping node hides it.
#[allow(clippy::type_complexity)]
fn spilled(
    card: Entity,
    bounds: Area,
    nodes: &Query<(
        &ComputedNode,
        &GlobalTransform,
        &InheritedVisibility,
        &Node,
        Option<&Children>,
    )>,
) -> Option<Entity> {
    let mut stack: Vec<Entity> = nodes
        .get(card)
        .ok()
        .and_then(|(.., children)| children)
        .map(|c| c.iter().collect())
        .unwrap_or_default();
    while let Some(entity) = stack.pop() {
        let Ok((node, transform, visible, style, children)) = nodes.get(entity) else {
            continue;
        };
        let area = Area::of(node, transform);
        if !visible.get() || area.empty() || style.position_type == PositionType::Absolute {
            continue;
        }
        if area.spills(bounds) {
            return Some(entity);
        }
        let clips =
            style.overflow.x != OverflowAxis::Visible || style.overflow.y != OverflowAxis::Visible;
        if !clips && let Some(children) = children {
            stack.extend(children.iter());
        }
    }
    None
}

#[allow(clippy::type_complexity)]
fn first_text(
    entity: Entity,
    nodes: &Query<(
        &ComputedNode,
        &GlobalTransform,
        &InheritedVisibility,
        &Node,
        Option<&Children>,
    )>,
    texts: &Query<&Text>,
) -> Option<String> {
    let mut queue = std::collections::VecDeque::from([entity]);
    while let Some(at) = queue.pop_front() {
        if let Ok(text) = texts.get(at)
            && text.0.chars().any(char::is_alphabetic)
        {
            return Some(text.0.chars().take(48).collect());
        }
        if let Ok((.., Some(children))) = nodes.get(at) {
            queue.extend(children.iter());
        }
    }
    None
}
