use cantrip_api::*;
use cantrip_mechanics::{effects, targets, typecycling};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(1, 2)], effects::return_each_target_to_hand),
    abilities: &[typecycling::basic_landcycling(
        mana("{2}"),
        "Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)",
    )],
    ..oracle::INFERNAL_REBIRTH
};
