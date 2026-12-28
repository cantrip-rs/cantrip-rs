use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Soul Shred deals 3 damage to target nonblack creature. You gain 3 life." (CR 120.3, 119.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], |g, item| effects::damage_target_and_gain_life(g, item, 3, 3)),
    ..oracle::SOUL_SHRED
};
