use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Each creature you control with a counter on it" (CR 122.1, 613.1f): a counter of any kind (its ruling), judged as the layers
/// stand, so the ability goes with the last counter.
fn your_creatures_with_a_counter(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && q.state().obj(affected).counters_in_all() > 0
}

/// "When Rishkar enters, put a +1/+1 counter on each of up to two target creatures." (CR 601.2c: two different ones) and "Each
/// creature you control with a counter on it has \"{T}: Add {G}.\"" (CR 613.1f; a mana ability, CR 605.1a).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_with_a_counter,
        statics::grant_delayed_ability,
        "Each creature you control with a counter on it has \"{T}: Add {G}.\"",
    )],
    abilities: &[triggered(
        THIS_ENTERS,
        effects::plus_one_counter_on_each_target,
        "When Rishkar enters, put a +1/+1 counter on each of up to two target creatures.",
    )
    .targets(&[targets::CREATURE.between(0, 2)])],
    delayed: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    ..oracle::RISHKAR_PEEMA_RENEGADE
};
