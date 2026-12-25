use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control that was turned face up this turn deals combat damage to a player" (CR 510.2, 708.8): the
/// creature you control (`creature_you_control_deals_combat_damage_to_player`) must have a `TurnedFaceUp` event this turn for it.
fn turned_face_up_this_turn_creature_you_control_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)?;
    let Event::Damage { source, .. } = event else { return None };
    let source = *source;
    q.history()
        .select(EventQuery::kind(EventMask::TURNED_FACE_UP).this_turn())
        .any(|r| matches!(r.event, Event::TurnedFaceUp { permanent, .. } if permanent == source))
        .then_some(fired)
}

/// "Target face-down attacking creature you control" (CR 115.1, 508.1, 708.2): a face-down permanent you control that is attacking.
fn face_down_attacking_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller && q.obj(id).face_down)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, turned_face_up_this_turn_creature_you_control_deals_combat_damage_to_player),
            effects::draw_a_card,
            "Whenever a creature you control that was turned face up this turn deals combat damage to a player, draw a card.",
        ),
        ability(TAP, effects::turn_first_target_face_up, "{T}: Turn target face-down attacking creature you control face up.")
            .targets(&[target(face_down_attacking_creature_you_control)]),
    ],
    ..oracle::KAUST_EYES_OF_THE_GLADE
};
