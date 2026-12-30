use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can block only creatures with flying."
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CanBlockOnlyCreaturesWithFlying]),
    abilities: &[ability(
        Cost::tap_untapped(2, untapped_subtype_you_control::<{ lands::sub(Subtype::Spirit) }>),
        effects::tap_targets,
        "Tap two untapped Spirits you control: Tap target creature you don't control.",
    )
    .targets(&[targets::CREATURE_YOU_DONT_CONTROL])],
    ..oracle::SHACKLEGEIST
};
