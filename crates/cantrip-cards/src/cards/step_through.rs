use cantrip_api::*;
use cantrip_mechanics::{effects, targets, typecycling};
use cantrip_oracle as oracle;

/// "Return two target creatures to their owners' hands" (CR 115.1, 608.2b): exactly two targets, and the wizardcycling
/// ability (CR 702.29e) searches for a Wizard card.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(2, 2)], effects::return_each_target_to_hand),
    abilities: &[typecycling::ability(
        Subtype::Wizard,
        mana("{2}"),
        "Wizardcycling {2} ({2}, Discard this card: Search your library for a Wizard card, reveal it, put it into your hand, then shuffle.)",
    )],
    ..oracle::STEP_THROUGH
};
