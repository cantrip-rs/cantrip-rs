use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Target creature you control deals damage equal to its power to another target creature." (CR 120.3, 608.2b): one-sided, the
/// power read as this resolves; with either target illegal then, no damage is dealt.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN], fight::first_target_bites_second),
    ..oracle::FALL_OF_THE_HAMMER
};
