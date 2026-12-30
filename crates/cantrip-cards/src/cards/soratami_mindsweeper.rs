use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}, Return a land you control to its owner's hand: Target player mills two cards." (CR 118.3, 602.2, 701.17a): returning
/// the land is part of the cost, paid before the ability goes on the stack, as Soratami Savant's cost is.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(return_to_hand(1, targets::filters::land)),
        effects::target_player_mills::<2>,
        "{2}, Return a land you control to its owner's hand: Target player mills two cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::SORATAMI_MINDSWEEPER
};
