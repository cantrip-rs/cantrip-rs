use cantrip_api::*;
use cantrip_mechanics::{effects::gain_matched_damage_life, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage),
        gain_matched_damage_life,
        "Whenever a creature you control deals combat damage, you gain that much life.",
    )
    .damage_amount()
    .sums_per_subject()],
    ..oracle::NOBLE_PURPOSE
};
