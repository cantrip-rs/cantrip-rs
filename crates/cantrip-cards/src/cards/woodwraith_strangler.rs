use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        exile_from_graveyard_of(1, targets::filters::creature),
        regenerate::this_effect,
        "Exile a creature card from your graveyard: Regenerate this creature.",
    )],
    ..oracle::WOODWRAITH_STRANGLER
};
