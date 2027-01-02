use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

// "Whenever this creature deals damage, you gain that much life." (CR 603.2, 120.1): any damage, combat or not, dealt by this creature.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DEALS_DAMAGE,
            effects::gain_matched_damage_life,
            "Whenever this creature deals damage, you gain that much life.",
        )
        .damage_amount(),
    ],
    ..oracle::KJELDORAN_GARGOYLE
};
