use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(RETURN_THIS, regenerate::target_effect, "Return this enchantment to its owner's hand: Regenerate target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::MOLTING_SKIN
};
