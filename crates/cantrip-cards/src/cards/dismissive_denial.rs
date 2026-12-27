use cantrip_api::*;
use cantrip_mechanics::{effects, targets, typecycling};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Counter target spell." (CR 701.6a)
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    // "Basic landcycling {2}" (CR 702.29e)
    abilities: &[typecycling::basic_landcycling(mana("{2}"), "Basic landcycling {2}")],
    ..oracle::DISMISSIVE_DENIAL
};
