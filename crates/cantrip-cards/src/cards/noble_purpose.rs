use cantrip_api::*;
use cantrip_mechanics::{effects::gain_matched_damage_life, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_DEALS_COMBAT_DAMAGE,
        gain_matched_damage_life,
        "Whenever a creature you control deals combat damage, you gain that much life.",
    )
    .damage_amount()],
    ..oracle::NOBLE_PURPOSE
};
