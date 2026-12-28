use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(discard_cards_at_random(1)),
        effects::damage_first_target::<1>,
        "{T}, Discard a card at random: This creature deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::MAGE_IL_VEC
};
