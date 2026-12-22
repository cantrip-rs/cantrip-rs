use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, your_creatures};
use cantrip_mechanics::{effects, training, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

/// "If you control a creature with a +1/+1 counter on it that attacked this turn" (CR 603.4): one creature that is both as this is
/// asked, whether or not it had the counter as it attacked (the ruling).
fn creature_with_counter_attacked(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| {
        q.chars(id).is(CardType::Creature) && q.obj(id).counters(CounterKind::PlusOne) > 0 && q.attacked_this_turn(id)
    })
}

/// Training is a triggered ability (CR 702.149a), given to each creature in layer 6 (CR 613.1f).
pub static CARD: CardDef = CardDef {
    delayed: &[training::TRIGGER],
    statics: &[static_ability(
        Layer::Ability,
        your_creatures,
        grant_delayed_ability,
        "Creatures you control have training. (Whenever a creature you control attacks with another creature with greater power, put a +1/+1 counter on the creature with lesser power.)",
    )],
    abilities: &[triggered(
        YOUR_END_STEP,
        |g, item| effects::draw(g, item, 1),
        "At the beginning of your end step, if you control a creature with a +1/+1 counter on it that attacked this turn, draw a card.",
    )
    .condition(creature_with_counter_attacked)],
    ..oracle::WARRIORS_RESOLVE
};
