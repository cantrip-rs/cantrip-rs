use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Dark Nourishment deals 3 damage to any target. You gain 3 life." (CR 120.3, 119.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], |g, item| effects::damage_target_and_gain_life(g, item, 3, 3)),
    ..oracle::DARK_NOURISHMENT
};
