use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Inferno Jet deals 6 damage to target opponent or planeswalker." (CR 120.3, 115.1): a sorcery, cast in the main phase only.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT_OR_PLANESWALKER], effects::damage_first_target::<6>),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::INFERNO_JET
};
