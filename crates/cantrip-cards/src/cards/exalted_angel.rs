use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage, you gain that much life" (CR 119.3): the shared gain of the amount the trigger captured.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage),
        effects::gain_matched_damage_life,
        "Whenever this creature deals damage, you gain that much life.",
    )
    .damage_amount()],
    ways: &[morph::way(Cost::mana(mana("{2}{W}{W}")), "Morph {2}{W}{W}")],
    ..oracle::EXALTED_ANGEL
};
