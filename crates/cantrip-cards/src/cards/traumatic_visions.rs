use cantrip_api::*;
use cantrip_mechanics::{effects, targets, typecycling};
use cantrip_oracle as oracle;

/// "Counter target spell." (CR 701.6a)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    abilities: &[typecycling::basic_landcycling(mana("{1}{U}"), "Basic landcycling {1}{U}")],
    ..oracle::TRAUMATIC_VISIONS
};
