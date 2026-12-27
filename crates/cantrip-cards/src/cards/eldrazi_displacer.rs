use cantrip_api::*;
use cantrip_mechanics::{devoid, exile_first_target_then_return_tapped, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(
        cost("{2}{C}"),
        exile_first_target_then_return_tapped,
        "{2}{C}: Exile another target creature, then return it to the battlefield tapped under its owner's control.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::ELDRAZI_DISPLACER
};
