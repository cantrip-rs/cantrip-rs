use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target player's life total becomes 10." (CR 119.5): not optional, and
/// the player may be the one who controls it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_player_life_total_becomes::<10>,
        "When this creature enters, target player's life total becomes 10.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::MAGISTER_SPHINX
};
