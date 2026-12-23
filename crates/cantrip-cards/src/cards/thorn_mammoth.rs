use cantrip_api::*;
use cantrip_mechanics::{fight, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::CREATURE }>),
        fight::this_fights_first_target,
        "Whenever this creature or another creature you control enters, this creature fights up to one target creature you don't control.",
    )
    .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()])],
    ..oracle::THORN_MAMMOTH
};
