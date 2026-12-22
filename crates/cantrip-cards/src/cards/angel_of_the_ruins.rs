use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS, typecycling};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::exile_targets, "When this creature enters, exile up to two target artifacts and/or enchantments.")
            .targets(&[targets::ARTIFACT_OR_ENCHANTMENT.between(0, 2)]),
        typecycling::ability(Subtype::Plains, mana("{2}"), "Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)"),
    ],
    ..oracle::ANGEL_OF_THE_RUINS
};
