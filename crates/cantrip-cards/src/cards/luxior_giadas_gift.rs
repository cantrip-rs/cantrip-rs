use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equip_planeswalker};
use cantrip_mechanics::statics::creature_too;
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1 for each counter on it." (CR 613.4c, 122.1): counters of every kind on that creature.
fn plus_one_for_each_counter_on_it(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let Some(creature) = view.state().obj(source).attached_to else { return };
    let count = view.state().obj(creature).counters_in_all() as i32;
    chars.power = chars.power.map(|p| p + count);
    chars.toughness = chars.toughness.map(|t| t + count);
}

/// "Equipped permanent isn't a planeswalker and is a creature in addition to its other types." (CR 205.1a-b, 613.1d): one effect. It
/// keeps its abilities and its loyalty counters, and is no planeswalker to anything that asks.
fn no_planeswalker_but_a_creature(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.types = TypeSet(chars.types.0 & !(1 << CardType::Planeswalker as u8));
    creature_too(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip_planeswalker(mana("{1}"), "Equip planeswalker {1}"), equip(mana("{3}"), "Equip {3}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_one_for_each_counter_on_it, "Equipped creature gets +1/+1 for each counter on it."),
        static_ability(
            Layer::Type,
            attached_object,
            no_planeswalker_but_a_creature,
            "Equipped permanent isn't a planeswalker and is a creature in addition to its other types. (Loyalty abilities can still be activated.)",
        ),
    ],
    ..oracle::LUXIOR_GIADAS_GIFT
};
