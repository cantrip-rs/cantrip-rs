use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each other creature you control with a +1/+1 counter on it" (CR 613.4c, 122.1): one for each such
/// creature, not one for each counter (the ruling), counted as the earlier layers left the creatures. The creature itself is left
/// out, though it may have a counter, and an opponent's creature is not counted.
fn plus_one_for_each_other_creature_with_a_counter(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let you = state.obj(source).controller;
    let n = state
        .battlefield()
        .iter()
        .filter(|&&id| {
            id != source
                && state.obj(id).controller == you
                && view.chars(id).is(CardType::Creature)
                && state.obj(id).counters(CounterKind::PlusOne) > 0
        })
        .count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_one_for_each_other_creature_with_a_counter,
        "This creature gets +1/+1 for each other creature you control with a +1/+1 counter on it.",
    )],
    abilities: &[ability(cost("{3}{W}"), effects::plus_one_counters_on_target::<1>, "{3}{W}: Put a +1/+1 counter on target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::HIGH_SENTINELS_OF_ARASHIN
};
