use cantrip_api::*;
use cantrip_mechanics::{effects, targets, typecycling};
use cantrip_oracle as oracle;

/// "Marvelous Melee deals 6 damage to target creature." (CR 120.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target::<6>),
    abilities: &[typecycling::basic_landcycling(mana("{2}"), "Basic landcycling {2}")],
    ..oracle::MARVELOUS_MELEE
};
