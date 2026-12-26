use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Flame Jet deals 3 damage to target player or planeswalker." (CR 120.3, 115.1): a sorcery, so cast only in the main phase
/// with an empty stack (CR 307.1).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER_OR_PLANESWALKER], effects::damage_first_target::<3>),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::FLAME_JET
};
