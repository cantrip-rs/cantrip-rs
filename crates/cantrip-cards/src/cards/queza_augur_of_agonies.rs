use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you draw a card, target opponent loses 1 life and you gain 1 life" (CR 119.3, 603.2, 608.2b): the opponent is the
/// trigger's target, and nothing happens if that opponent is no longer legal.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DRAW_A_CARD,
        effects::target_player_loses_n_life_you_gain_n::<1>,
        "Whenever you draw a card, target opponent loses 1 life and you gain 1 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::QUEZA_AUGUR_OF_AGONIES
};
