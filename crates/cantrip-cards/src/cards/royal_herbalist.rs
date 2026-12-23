use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(library::exile_top_cost(1)),
        effects::gain_life_amount::<1>,
        "{2}, Exile the top card of your library: You gain 1 life.",
    )],
    ..oracle::ROYAL_HERBALIST
};
