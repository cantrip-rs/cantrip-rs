use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(sacrifice(1, targets::filters::any)),
        effects::return_first_target_to_hand,
        "{2}, Sacrifice a permanent: Return target creature to its owner's hand.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::BARRIN_MASTER_WIZARD
};
