use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever another black creature you control enters, target creature gains intimidate until end of turn." (CR 603.1, 611.2a,
/// 702.13.) The target is chosen as the trigger goes on the stack and must still be a creature as it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_creature_of_color_you_control_enters::<{ Color::Black as u8 }>),
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Intimidate]).0 }>,
        "Whenever another black creature you control enters, target creature gains intimidate until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SHADOW_ALLEY_DENIZEN
};
