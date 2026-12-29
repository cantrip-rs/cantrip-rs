use cantrip_api::*;
use cantrip_mechanics::{chosen_type, morph};
use cantrip_oracle as oracle;

/// Morph {3}{U}{U} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{U}{U}")), "Morph {3}{U}{U}")],
    abilities: &[ability(
        cost("{1}"),
        chosen_type::this_becomes_the_creature_type_of_your_choice,
        "{1}: This creature becomes the creature type of your choice until end of turn.",
    )],
    ..oracle::MISTFORM_SHRIEKER
};
