use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control. It gains reach, trample, hexproof, and indestructible until end of turn"
/// (CR 122.1, 611.2a, 702.11, 702.12, 702.17, 702.19).
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE_YOU_CONTROL],
        effects::plus_one_counters_on_first_target_that_gains_until_end_of_turn::<
            1,
            { Keywords::of(&[Keyword::Reach, Keyword::Trample, Keyword::Hexproof, Keyword::Indestructible]).0 },
        >,
    ),
    ..oracle::GAEAS_GIFT
};
