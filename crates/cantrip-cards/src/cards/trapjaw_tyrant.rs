use cantrip_api::*;
use cantrip_mechanics::{exile_target_until_leaves_effect, triggers::THIS_TAKES_DAMAGE, targets};
use cantrip_oracle as oracle;

/// "exile target creature an opponent controls until this creature leaves the battlefield" (CR 610.3): the exile is
/// not made at all if this creature has already left (CR 610.3b), so a lethal hit exiles nothing. Enrage: CR 207.2c, 603.2c,
/// 510.2, 113.7a.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        exile_target_until_leaves_effect,
        "Enrage \u{2014} Whenever this creature is dealt damage, exile target creature an opponent controls until this creature leaves the battlefield.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::TRAPJAW_TYRANT
};
