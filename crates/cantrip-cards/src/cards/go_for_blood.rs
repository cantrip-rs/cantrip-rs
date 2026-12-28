use cantrip_api::*;
use cantrip_mechanics::{fight, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature you control fights target creature you don't control" (CR 701.14a): the first target is one of yours and the
/// second one you don't, each dealing damage equal to its power to the other.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], fight::first_target_fights_second),
    abilities: &[triggers::cycling(mana("{1}"), "Cycling {1} ({1}, Discard this card: Draw a card.)")],
    ..oracle::GO_FOR_BLOOD
};
