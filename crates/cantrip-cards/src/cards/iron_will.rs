use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Target creature gets +0/+4 until end of turn. (CR 613.4c)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<0, 4>),
    ..oracle::IRON_WILL
};
