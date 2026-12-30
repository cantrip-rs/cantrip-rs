use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "Whenever this creature is dealt damage, you and target opponent each draw a card." (CR 603.2, 121.2c): the two draw in turn order,
/// and neither does if the opponent is no longer a legal target (its 2021-07-23 ruling, CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::you_and_first_target_player_each_draw::<1>,
        "Whenever this creature is dealt damage, you and target opponent each draw a card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::FLUMPH
};
