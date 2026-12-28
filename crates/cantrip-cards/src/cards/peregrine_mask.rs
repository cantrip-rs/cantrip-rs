use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_defender, have_flying_and_first_strike};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        // All three abilities are given in layer 6 (CR 613.1f).
        static_ability(Layer::Ability, attached_object, have_defender, "Equipped creature has defender, flying, and first strike."),
        static_ability(Layer::Ability, attached_object, have_flying_and_first_strike, "Equipped creature has defender, flying, and first strike."),
    ],
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    ..oracle::PEREGRINE_MASK
};
