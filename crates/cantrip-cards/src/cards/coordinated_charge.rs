use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Creatures you control get +2/+1 until end of turn." (CR 611.2a, 611.2c): the creatures you control as the spell resolves,
/// not those that come later.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get::<2, 1>),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::COORDINATED_CHARGE
};
