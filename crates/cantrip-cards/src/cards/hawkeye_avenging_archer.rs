use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls dies, if Hawkeye dealt damage to it this turn" (CR 603.4, 603.10a): damage of any kind
/// (CR 120.2). Whether Hawkeye did is settled once the creature is dead, so asking again as the ability resolves would change nothing.
fn a_creature_it_damaged_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_an_opponent_controls_dies(q, me, event)?;
    let Event::ZoneChange { old, .. } = event else { return None };
    history::was_dealt_damage_by_this_turn(q.history(), *old, me.source).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_creature_it_damaged_dies),
            effects::draw_a_card,
            "Whenever a creature an opponent controls dies, if Hawkeye dealt damage to it this turn, draw a card.",
        ),
        ability(TAP, effects::damage_first_target::<1>, "{T}: Hawkeye deals 1 damage to any target.").targets(&[targets::ANY]),
    ],
    ..oracle::HAWKEYE_AVENGING_ARCHER
};
