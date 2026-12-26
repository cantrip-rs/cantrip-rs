use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Destroy target creature with power 2 or less. (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    spell: spell(&[targets::CREATURE_WITH_POWER_2_OR_LESS], effects::destroy_first_target),
    ..oracle::SWAT
};
