use cantrip_api::*;
use cantrip_mechanics::{awaken, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "It gains lifelink until end of turn" (CR 702.15), if it is still on the battlefield (CR 400.7).
fn it_gains_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if targets::permanent(g, creature) {
        effects::gain_lifelink_until_end_of_turn(g, item.object, creature);
    }
    Ok(())
}

/// "Whenever a creature attacks this turn, it gains lifelink until end of turn." (CR 603.7b), a delayed triggered ability made as the
/// spell resolves, then awaken 4 (CR 702.113a): the awakened land is a creature like any other if it attacks.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.delayed_trigger(DelayedWhen::ThisTurn, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    awaken::awaken(g, item, 4)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[awaken::way(mana("{4}{W}"), "Awaken 4\u{2014}{4}{W}")],
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::a_creature_attacks),
        it_gains_lifelink,
        "Whenever a creature attacks this turn, it gains lifelink until end of turn.",
    )],
    ..oracle::ONDU_RISING
};
