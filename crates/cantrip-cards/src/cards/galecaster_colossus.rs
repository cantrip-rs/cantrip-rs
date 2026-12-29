use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        // "Tap an untapped Wizard you control": any untapped Wizard, Galecaster Colossus itself included.
        tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Wizard) }>),
        effects::return_first_target_to_hand,
        "Tap an untapped Wizard you control: Return target nonland permanent you don't control to its owner's hand.",
    )
    .targets(&[targets::NONLAND_PERMANENT_YOU_DONT_CONTROL])],
    ..oracle::GALECASTER_COLOSSUS
};
