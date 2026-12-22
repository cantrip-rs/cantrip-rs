use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "it deals 5 damage to target creature an opponent controls" (CR 120.3): this creature is the source, and the damage is
/// dealt even if this creature has already left the battlefield, as it last existed (CR 113.7a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::damage_first_target::<5>,
        "Enrage \u{2014} Whenever this creature is dealt damage, it deals 5 damage to target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::NEEDLETOOTH_RAPTOR
};
