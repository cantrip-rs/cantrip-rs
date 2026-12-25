use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(exile_from_graveyard_of(1, targets::filters::creature)),
        effects::gain_life_amount::<1>,
        "{W}, Exile a creature card from your graveyard: You gain 1 life.",
    )],
    ..oracle::SOUL_SHEPHERD
};
