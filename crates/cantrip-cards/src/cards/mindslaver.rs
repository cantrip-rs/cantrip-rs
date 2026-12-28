use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}, {T}").and(SACRIFICE_THIS),
        effects::control_target_player_next_turn,
        "{4}, {T}, Sacrifice Mindslaver: You control target player during that player's next turn. (You see all cards that player could see and make all decisions for them.)",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::MINDSLAVER
};
