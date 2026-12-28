use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(discard_cards_at_random(1)),
        effects::damage_first_target::<2>,
        "{2}, Discard a card at random: This creature deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::OGRE_SHAMAN
};
