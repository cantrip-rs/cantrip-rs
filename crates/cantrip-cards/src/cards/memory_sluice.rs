use cantrip_api::*;
use cantrip_mechanics::{conspire, effects, targets};
use cantrip_oracle as oracle;

/// "Target player mills four cards" (CR 701.17a): the spell's one target is a player, and the mill is of that player's library. A
/// copy made by conspire may name a different player (CR 707.10c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_mills::<4>),
    optional_cost: Some(conspire::OPTIONAL),
    labels: &["Cast without conspire", "Conspire: tap two untapped creatures you control that share a color with it"],
    abilities: &[conspire::printed("Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)")],
    ..oracle::MEMORY_SLUICE
};
