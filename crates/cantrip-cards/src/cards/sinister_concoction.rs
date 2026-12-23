use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(Cost::pay_life(1)).and(library::mill_cost(1)).and(discard_cards(1)).and(SACRIFICE_THIS),
        effects::destroy_first_target,
        "{B}, Pay 1 life, Mill a card, Discard a card, Sacrifice this enchantment: Destroy target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SINISTER_CONCOCTION
};
