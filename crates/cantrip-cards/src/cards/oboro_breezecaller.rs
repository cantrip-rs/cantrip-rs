use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(return_to_hand(1, targets::filters::land)),
        effects::untap_targets,
        "{2}, Return a land you control to its owner's hand: Untap target land.",
    )
    .targets(&[targets::LAND])],
    ..oracle::OBORO_BREEZECALLER
};
