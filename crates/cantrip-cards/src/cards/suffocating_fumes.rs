use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Creatures your opponents control get -1/-1 until end of turn." (CR 611.2a, 611.2c): the set is fixed as the spell resolves,
/// so a creature an opponent gets later this turn is not affected.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_your_opponents_control_get::<-1, -1>),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::SUFFOCATING_FUMES
};
