use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

// "Whenever this creature is dealt combat damage, you gain that much life." (CR 120.2a, 510.2, 603.2): combat damage only, so
// noncombat damage gains nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DEALT_COMBAT_DAMAGE,
            effects::gain_matched_damage_life,
            "Whenever this creature is dealt combat damage, you gain that much life.",
        )
        .damage_amount(),
    ],
    ..oracle::WALL_OF_ESSENCE
};
