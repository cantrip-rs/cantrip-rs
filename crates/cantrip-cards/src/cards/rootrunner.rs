use cantrip_api::*;
use cantrip_mechanics::{effects, soulshift, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{G}{G}").and(SACRIFICE_THIS),
            effects::put_first_target_on_top_of_library,
            "{G}{G}, Sacrifice this creature: Put target land on top of its owner's library.",
        )
        .targets(&[targets::LAND]),
        soulshift::trigger::<3>("Soulshift 3"),
    ],
    ..oracle::ROOTRUNNER
};
