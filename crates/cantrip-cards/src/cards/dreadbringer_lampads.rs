use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever this creature or another enchantment you control enters, target creature gains intimidate until end of
    // turn." (CR 603.6a, 700.7, 611.2a, 702.13)
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Intimidate]).0 }>,
        "Constellation — Whenever this creature or another enchantment you control enters, target creature gains intimidate until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::DREADBRINGER_LAMPADS
};
