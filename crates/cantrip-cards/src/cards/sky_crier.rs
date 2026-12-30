use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{3}{W}: You and target opponent each draw a card." (CR 121.2c): in turn order from the active player.
    abilities: &[ability(
        cost("{3}{W}"),
        effects::you_and_first_target_player_each_draw::<1>,
        "{3}{W}: You and target opponent each draw a card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::SKY_CRIER
};
