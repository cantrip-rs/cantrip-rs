use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "it deals 3 damage to target opponent or planeswalker" (CR 120.3): this creature is the source, dealt even if it has already
/// left the battlefield (CR 113.7a). Enrage: CR 207.2c, 603.2c, 510.2.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::damage_first_target::<3>,
        "Enrage \u{2014} Whenever this creature is dealt damage, it deals 3 damage to target opponent or planeswalker.",
    )
    .targets(&[targets::OPPONENT_OR_PLANESWALKER])],
    ..oracle::SUN_CROWNED_HUNTERS
};
