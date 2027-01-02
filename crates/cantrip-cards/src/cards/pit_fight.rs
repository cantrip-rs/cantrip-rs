use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Target creature you control fights another target creature." (CR 701.14a, 701.14b): the second is any creature but the
/// first, and with either target illegal neither deals damage.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN], fight::first_target_fights_second),
    ..oracle::PIT_FIGHT
};
