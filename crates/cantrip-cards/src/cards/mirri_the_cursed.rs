use cantrip_api::*;
use cantrip_mechanics::{effects::plus_one_counter_on_this, triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE};
use cantrip_oracle as oracle;

/// "Whenever Mirri deals combat damage to a creature, put a +1/+1 counter on Mirri." It triggers once for each creature Mirri
/// damages (CR 603.2c), and not for damage to a player. Stinkweed Imp prints the same trigger for itself.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(DEALS_COMBAT_DAMAGE_TO_A_CREATURE, plus_one_counter_on_this,
        "Whenever Mirri deals combat damage to a creature, put a +1/+1 counter on Mirri.")],
    ..oracle::MIRRI_THE_CURSED
};
