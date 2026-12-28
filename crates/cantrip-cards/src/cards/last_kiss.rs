use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Last Kiss deals 2 damage to target creature and you gain 2 life" (CR 120.3, 119.3). With its one target illegal the spell doesn't
/// resolve (CR 608.2b), and no life is gained; the life is gained even if the damage is prevented (rulings of 2010-06-15).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| effects::damage_target_and_gain_life(g, item, 2, 2)),
    ..oracle::LAST_KISS
};
