use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "it deals 2 damage to target opponent or planeswalker" (CR 120.3): this creature is the source of the damage, dealt even if
/// it has already left the battlefield (CR 113.7a). Enrage: CR 207.2c, 603.2c, 510.2.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::damage_first_target::<2>,
        "Enrage \u{2014} Whenever this creature is dealt damage, it deals 2 damage to target opponent or planeswalker.",
    )
    .targets(&[targets::OPPONENT_OR_PLANESWALKER])],
    ..oracle::FRILLED_DEATHSPITTER
};
