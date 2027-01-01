use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_CREATURE_DEALS_DAMAGE,
        effects::gain_matched_damage_life,
        "Whenever enchanted creature deals damage, you gain that much life.",
    )
    .damage_amount()],
    enchant: Some(targets::CREATURE),
    ..oracle::VAMPIRIC_LINK
};
