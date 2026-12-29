use cantrip_api::*;
use cantrip_mechanics::{counters, targets, triggers};
use cantrip_oracle as oracle;

fn has_everything_counter(q: &dyn LayerQuery, id: ObjectId) -> bool {
    q.state().obj(id).counters(CounterKind::Everything) > 0
}

/// "Each land with an everything counter on it" (CR 611.3a): any player's, while Omo's ability applies.
fn land_with_counter(q: &dyn LayerQuery, _: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Land) && has_everything_counter(q, affected)
}

/// "Each nonland creature with an everything counter on it": a land creature is not one.
fn nonland_creature_with_counter(q: &dyn LayerQuery, _: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && !so_far.is(CardType::Land) && has_everything_counter(q, affected)
}

/// "Is every land type in addition to its other types." (CR 205.3i, 305.7): every land type, so its basic land types give it
/// their mana abilities (CR 305.6).
fn every_land_type(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.subtypes = chars.subtypes.union(SubtypeSet::LAND_TYPES);
}

/// "Put an everything counter on each of up to one target land and up to one target creature." (CR 115.3, 115.9a, 608.2b,
/// 122.6): at once, each target still legal; a permanent that is both, chosen for each instance of "target", gets one for each.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        counters::one_on_each_target::<{ CounterKind::Everything as usize }>,
        "Whenever Omo enters or attacks, put an everything counter on each of up to one target land and up to one target creature.",
    )
    .targets(&[
        up_to_one(targets::land_filter).labelled("Land"),
        up_to_one(targets::creature_filter).labelled("Creature"),
    ])],
    statics: &[
        static_ability(Layer::Type, land_with_counter, every_land_type, "Each land with an everything counter on it is every land type in addition to its other types."),
        static_ability(Layer::Type, nonland_creature_with_counter, cantrip_mechanics::statics::all_creature_types, "Each nonland creature with an everything counter on it is every creature type."),
    ],
    ..oracle::OMO_QUEEN_OF_VESUVA
};
