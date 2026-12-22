use cantrip_api::*;
use cantrip_mechanics::effects::gain_matched_damage_life;
use cantrip_mechanics::triggers::THIS_DEALT_DAMAGE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        THIS_DEALT_DAMAGE,
        gain_matched_damage_life,
        "Whenever this creature is dealt damage, you gain that much life.",
    ).damage_amount(),
    ],
    ..oracle::WALL_OF_HOPE
};
