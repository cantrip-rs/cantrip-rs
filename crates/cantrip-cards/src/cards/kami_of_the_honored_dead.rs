use cantrip_api::*;
use cantrip_mechanics::{effects, soulshift, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DEALT_DAMAGE,
            effects::gain_matched_damage_life,
            "Whenever this creature is dealt damage, you gain that much life.",
        )
        .damage_amount(),
        soulshift::trigger::<6>("Soulshift 6"),
    ],
    ..oracle::KAMI_OF_THE_HONORED_DEAD
};
