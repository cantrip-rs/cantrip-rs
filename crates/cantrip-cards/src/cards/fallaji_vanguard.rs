use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::CREATURE }>),
        effects::target_creature_gets::<2, 0>,
        "Whenever this creature or another creature you control enters, target creature gets +2/+0 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::FALLAJI_VANGUARD
};
