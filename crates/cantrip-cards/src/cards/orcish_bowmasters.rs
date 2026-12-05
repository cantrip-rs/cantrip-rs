use cantrip_api::*;
use cantrip_mechanics::{amass::amass, damage_target, history::first_draw_in_own_draw_step, targets, tokens};
use cantrip_oracle as oracle;

/// "When this creature enters and whenever an opponent draws a card except the first one they draw in each of their draw
/// steps": one ability with two conditions (CR 603.2), so the damage and the amass are always one resolution.
fn enters_or_opponent_draws(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if *new == source && to.is(ZoneKind::Battlefield) => Fired::PLAIN,
        Event::Drew { player, .. } if *player != q.controller(source) && !first_draw_in_own_draw_step(q, *player) => Fired::PLAIN,
        _ => None,
    }
}

/// This creature deals 1 damage to any target. Then amass Orcs 1. A target that has become illegal takes both away (CR 608.2b).
fn shoot_and_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 1);
    amass(g, item.controller, item.object, &tokens::ORC_ARMY, Subtype::Orc, 1)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::DREW.0), enters_or_opponent_draws), shoot_and_amass, "When this creature enters and whenever an opponent draws a card except the first one they draw in each of their draw steps, this creature deals 1 damage to any target. Then amass Orcs 1.")
        .targets(&[targets::ANY])],
    ..oracle::ORCISH_BOWMASTERS
};
