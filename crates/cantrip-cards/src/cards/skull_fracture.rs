use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Target player discards a card." (CR 701.9a): the chosen player discards one card of their choice.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards::<1>),
    ways: &[flashback::way(cost("{3}{B}"), "Flashback {3}{B}")],
    ..oracle::SKULL_FRACTURE
};
