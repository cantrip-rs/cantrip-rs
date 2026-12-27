use cantrip_api::*;
use cantrip_mechanics::{effects, targets, typecycling};
use cantrip_oracle as oracle;

/// "Fiery Fall deals 5 damage to target creature." (CR 120.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target::<5>),
    abilities: &[typecycling::basic_landcycling(mana("{1}{R}"), "Basic landcycling {1}{R}")],
    ..oracle::FIERY_FALL
};
