use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever this creature or another enchantment you control enters, creatures you control gain trample until end of
    // turn." (CR 603.6a, 700.7, 611.2a, 702.19)
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>,
        "Constellation — Whenever this creature or another enchantment you control enters, creatures you control gain trample until end of turn.",
    )],
    ..oracle::HUMBLER_OF_MORTALS
};
