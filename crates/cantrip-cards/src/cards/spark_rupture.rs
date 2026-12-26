use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Each planeswalker with one or more loyalty counters on it loses all abilities and is a creature with power and toughness
/// each equal to the number of loyalty counters on it." Three layers of one effect (CR 613.6): it becomes a creature
/// in layer 4 (CR 613.1d), the abilities are taken away in layer 6 (CR 613.1f), and the base power and
/// toughness is set in layer 7b (CR 613.4b) to the loyalty counters, which it counts as the layer applies (CR 122.1).
const TEXT: &str = "Each planeswalker with one or more loyalty counters on it loses all abilities and is a creature with power and toughness each equal to the number of loyalty counters on it.";

/// A planeswalker, as the layers before have it, with one or more loyalty counters on it.
fn planeswalker_with_loyalty(q: &dyn LayerQuery, _: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Planeswalker) && q.state().obj(affected).counters(CounterKind::Loyalty) > 0
}

/// "... is a creature" (CR 205.1a, 613.1d): not "in addition to its other types", so creature is its one card type, and it is no longer
/// a planeswalker (the ruling). The core takes the planeswalker types with the card type; its supertypes stay.
fn creature_and_no_other_card_type(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.types = TypeSet::of(&[CardType::Creature]);
}

/// Base power and toughness each equal to the loyalty counters on the planeswalker (CR 613.4b, 122.1).
fn base_loyalty(q: &dyn LayerQuery, _: ObjectId, affected: ObjectId, chars: &mut Chars) {
    let loyalty = q.state().obj(affected).counters(CounterKind::Loyalty) as i32;
    chars.power = Some(loyalty);
    chars.toughness = Some(loyalty);
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this enchantment enters, draw a card.")],
    statics: &[
        static_ability(Layer::Type, planeswalker_with_loyalty, creature_and_no_other_card_type, TEXT),
        loses_all_abilities(planeswalker_with_loyalty, TEXT).continues(),
        static_ability_for_each(Layer::PtSet, planeswalker_with_loyalty, base_loyalty, TEXT).continues(),
    ],
    ..oracle::SPARK_RUPTURE
};
