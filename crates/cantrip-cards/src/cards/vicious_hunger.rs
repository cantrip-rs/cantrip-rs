use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Vicious Hunger deals 2 damage to target creature and you gain 2 life." (CR 120.3, 119.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| effects::damage_target_and_gain_life(g, item, 2, 2)),
    ..oracle::VICIOUS_HUNGER
};
