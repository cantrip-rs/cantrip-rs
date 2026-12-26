use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Destroy target creature with power 4 or greater." (CR 701.8a, 115.1): the power is checked as the spell is cast and again
/// as it resolves (CR 608.2b), so a creature that has shrunk below 4 is not destroyed.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_POWER_4_OR_GREATER], effects::destroy_first_target),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::RADIANTS_JUDGMENT
};
