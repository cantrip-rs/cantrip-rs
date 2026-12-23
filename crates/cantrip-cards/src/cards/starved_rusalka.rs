use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(sacrifice(1, filters::creature)),
        effects::gain_life_amount::<1>,
        "{G}, Sacrifice a creature: You gain 1 life.",
    )],
    ..oracle::STARVED_RUSALKA
};
