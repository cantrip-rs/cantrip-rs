use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
                triggers::THIS_DEALS_DAMAGE,
                effects::gain_matched_damage_life,
                "Whenever this creature deals damage, you gain that much life.",
            )
            .damage_amount(),
    ],
    ..oracle::EL_HAJJ_J
};
