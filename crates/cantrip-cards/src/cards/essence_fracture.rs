use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Return two target creatures to their owners' hands." (CR 115.1, 400.3): exactly two creatures are chosen as the spell is
/// cast; those still legal when it resolves go back to their owners' hands together.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(2, 2)], effects::return_each_target_to_hand),
    abilities: &[triggers::cycling(mana("{2}{U}"), "Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)")],
    ..oracle::ESSENCE_FRACTURE
};
