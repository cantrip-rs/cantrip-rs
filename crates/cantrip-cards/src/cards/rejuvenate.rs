use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// You gain 6 life. (CR 119.3)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    spell: spell(&[], effects::gain_life_amount::<6>),
    ..oracle::REJUVENATE
};
