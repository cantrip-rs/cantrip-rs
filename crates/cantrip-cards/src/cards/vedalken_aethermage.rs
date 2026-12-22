use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers::THIS_ENTERS, typecycling};
use cantrip_oracle as oracle;

/// "When this creature enters, return target Sliver to its owner's hand." and Wizardcycling {3} (CR 702.29e).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, return target Sliver to its owner's hand.")
            .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Sliver) }>)]),
        typecycling::ability(
            Subtype::Wizard,
            mana("{3}"),
            "Wizardcycling {3} ({3}, Discard this card: Search your library for a Wizard card, reveal it, put it into your hand, then shuffle.)",
        ),
    ],
    ..oracle::VEDALKEN_AETHERMAGE
};
