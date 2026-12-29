use cantrip_api::*;
use cantrip_mechanics::{effects, storm, targets};
use cantrip_oracle as oracle;

/// "Target player reveals a card at random from their hand. Ignite Memories deals damage to that player equal to that card's mana
/// value." (CR 701.9b, 701.20a, 202.3): each copy storm makes (CR 702.40a) is a source of its own and picks a card of its own.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::first_target_reveals_at_random_and_takes_its_mana_value),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)")],
    ..oracle::IGNITE_MEMORIES
};
